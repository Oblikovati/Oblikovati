// SPDX-License-Identifier: GPL-2.0-only
//! Dual-scope WiX v4 `.wxs` generator (per-user zero-UAC default + per-machine, #4318).

use crate::{
    channel::{Channel, ChannelIdentity},
    executable_names::{CLI_BINARY, GUI_BINARY, WINDOWS_THUMBNAILER_DLL},
    platform::validate_version,
    process::BuildResult,
    tree::{all_files, relative_name},
};
use std::path::Path;

const THUMBNAIL_CLSID: &str = "{B7E2D4C1-4A9F-4C6B-9E12-8F3A2C5D6E01}";
const SHELL_THUMB_HANDLER_GUID: &str = "{e357fccd-a995-4576-b01f-234630154e96}";

const DOC_TYPES: [(&str, &str, &str); 6] = [
    ("opd", "Oblikovati.Part.1", "Oblikovati Part Document"),
    (
        "oad",
        "Oblikovati.Assembly.1",
        "Oblikovati Assembly Document",
    ),
    ("odd", "Oblikovati.Drawing.1", "Oblikovati Drawing Document"),
    (
        "ord",
        "Oblikovati.Presentation.1",
        "Oblikovati Presentation Document",
    ),
    (
        "oif",
        "Oblikovati.iFeature.1",
        "Oblikovati iFeature Document",
    ),
    ("obk", "Oblikovati.Legacy.1", "Oblikovati Legacy Package"),
];

/// Map a 4-field Oblikovati version into a monotonic 3-field MSI version (`0..255.0..255.0..65535`).
pub(crate) fn msi_version(product_version: &str) -> BuildResult<String> {
    validate_version(product_version)?;
    let base = product_version.split('-').next().unwrap_or(product_version);
    let nums: Vec<u64> = base
        .split('.')
        .map(|s| s.parse::<u64>().unwrap_or(0))
        .collect();
    let major = nums.first().copied().unwrap_or(0).min(255);
    let minor = nums.get(2).copied().unwrap_or(0).min(255);
    let build = nums
        .get(1)
        .copied()
        .unwrap_or(0)
        .saturating_mul(100)
        .saturating_add(nums.get(3).copied().unwrap_or(0))
        .min(65535);
    Ok(format!("{major}.{minor}.{build}"))
}

const WIX_PROLOG: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<Wix xmlns=\"http://wixtoolset.org/schemas/v4/wxs\">\n";

const WIX_MAIN_FEATURE_REFS: &str = "\
      <ComponentGroupRef Id=\"ProductComponents\" />\n\
      <ComponentGroupRef Id=\"ShareResources\" />\n\
      <ComponentGroupRef Id=\"StartMenuShortcuts\" />\n\
    </Feature>\n  </Package>\n</Wix>\n";

/// Render a complete WiX v4 `.wxs` manifest supporting per-user zero-UAC and per-machine installs.
pub(crate) fn render_wxs(
    target: &str,
    version: &str,
    stage: &Path,
    resources: &Path,
) -> BuildResult<String> {
    let id = Channel::from_version(version).identity();
    let (msi_ver, arch) = (msi_version(version)?, wix_arch(target)?);
    let head = render_package_header(id, &msi_ver, version, arch, resources);
    let dirs = render_directories(id.display_name);
    let prod = render_product_components(stage)?;
    let share = render_share_components(stage, resources)?;
    let menu = render_start_menu(id);
    Ok(format!(
        "{head}{dirs}{prod}{share}{menu}    <Feature Id=\"MainFeature\" Title=\"{}\" Level=\"1\">\n{WIX_MAIN_FEATURE_REFS}",
        id.display_name
    ))
}

const WIX_STATIC_PROPS: &str = "\
    <MediaTemplate EmbedCab=\"yes\" />\n\
    <Property Id=\"ALLUSERS\" Value=\"2\" /><Property Id=\"MSIINSTALLPERUSER\" Value=\"1\" />\n\
    <Property Id=\"ARPPRODUCTICON\" Value=\"OblikovatiAppIcon\" />\n\
    <Property Id=\"ARPURLINFOABOUT\" Value=\"https://github.com/Oblikovati/Oblikovati\" />\n\
    <Property Id=\"ARPHELPLINK\" Value=\"https://github.com/Oblikovati/Oblikovati/issues\" />\n";

fn render_package_header(
    id: ChannelIdentity,
    msi_ver: &str,
    version: &str,
    arch: &str,
    resources: &Path,
) -> String {
    let (name, code) = (id.display_name, id.windows_upgrade_code);
    let res = resources.display();
    format!(
        "{WIX_PROLOG}  <Package Name=\"{name}\" Manufacturer=\"Oblikovati Project\" Version=\"{msi_ver}\" UpgradeCode=\"{code}\" Scope=\"perUserOrMachine\">\n\
             <SummaryInformation Description=\"{name} Parametric CAD ({arch})\" />\n\
             <MajorUpgrade Schedule=\"afterInstallValidate\" AllowDowngrades=\"no\" DowngradeErrorMessage=\"A newer version of {name} is already installed.\" />\n\
         {WIX_STATIC_PROPS}    <Property Id=\"OBLIKOVATIPRODUCTVERSION\" Value=\"{version}\" />\n\
             <Icon Id=\"OblikovatiAppIcon\" SourceFile=\"{res}\\icons\\oblikovati.ico\" />\n"
    )
}

fn render_directories(display_name: &str) -> String {
    format!(
        "    <StandardDirectory Id=\"ProgramFiles64Folder\">\n\
               <Directory Id=\"INSTALLFOLDER\" Name=\"{display_name}\">\n\
                 <Directory Id=\"BinDir\" Name=\"bin\" />\n\
                 <Directory Id=\"ShareDir\" Name=\"share\">\n\
                   <Directory Id=\"ShareAppDir\" Name=\"oblikovati-rust\" />\n\
                 </Directory>\n\
               </Directory>\n\
             </StandardDirectory>\n\
             <StandardDirectory Id=\"ProgramMenuFolder\">\n\
               <Directory Id=\"AppMenuFolder\" Name=\"{display_name}\" />\n\
             </StandardDirectory>\n"
    )
}

fn render_product_components(stage: &Path) -> BuildResult<String> {
    let bins = render_cli_and_gui_components(stage);
    let thumb = render_thumbnailer_component(stage);
    let dlls = render_runtime_dlls(stage)?;
    Ok(format!(
        "    <ComponentGroup Id=\"ProductComponents\" Directory=\"BinDir\">\n{bins}{thumb}{dlls}    </ComponentGroup>\n"
    ))
}

fn render_cli_and_gui_components(stage: &Path) -> String {
    let s = stage.display();
    format!(
        "      <Component Id=\"CliExecutable\" Guid=\"*\">\n\
                 <File Id=\"OblikovatiCliExe\" Source=\"{s}\\bin\\{CLI_BINARY}.exe\" KeyPath=\"yes\" />\n\
                 <Environment Id=\"PathEntry\" Name=\"PATH\" Value=\"[BinDir]\" Permanent=\"no\" Part=\"last\" Action=\"set\" System=\"no\" />\n\
               </Component>\n\
               <Component Id=\"GuiExecutable\" Guid=\"*\">\n\
                 <File Id=\"OblikovatiGuiExe\" Source=\"{s}\\bin\\{GUI_BINARY}.exe\" KeyPath=\"yes\" />\n\
               </Component>\n"
    )
}

fn render_thumbnailer_component(stage: &Path) -> String {
    let s = stage.display();
    let doc_regs = render_doc_registrations();
    format!(
        "      <Component Id=\"ThumbnailComDll\" Guid=\"*\">\n\
                 <File Id=\"ThumbProviderDll\" Source=\"{s}\\bin\\{WINDOWS_THUMBNAILER_DLL}\" KeyPath=\"yes\" />\n\
                 <RegistryValue Root=\"HKMU\" Key=\"Software\\Classes\\CLSID\\{THUMBNAIL_CLSID}\" Value=\"Oblikovati Thumbnail Provider\" Type=\"string\" />\n\
                 <RegistryValue Root=\"HKMU\" Key=\"Software\\Classes\\CLSID\\{THUMBNAIL_CLSID}\\InprocServer32\" Value=\"[#ThumbProviderDll]\" Type=\"string\" />\n\
                 <RegistryValue Root=\"HKMU\" Key=\"Software\\Classes\\CLSID\\{THUMBNAIL_CLSID}\\InprocServer32\" Name=\"ThreadingModel\" Value=\"Both\" Type=\"string\" />\n\
         {doc_regs}\
               </Component>\n"
    )
}

fn render_runtime_dlls(stage: &Path) -> BuildResult<String> {
    let bin_dir = stage.join("bin");
    if !bin_dir.is_dir() {
        return Ok(String::new());
    }
    let mut out = String::new();
    for (idx, file) in collect_extra_dlls(&bin_dir)?.iter().enumerate() {
        out.push_str(&format!(
            "      <Component Id=\"RuntimeDll_{idx}\" Guid=\"*\">\n\
                     <File Id=\"RuntimeDllFile_{idx}\" Source=\"{}\" KeyPath=\"yes\" />\n\
                   </Component>\n",
            file.display()
        ));
    }
    Ok(out)
}

fn collect_extra_dlls(bin_dir: &Path) -> BuildResult<Vec<std::path::PathBuf>> {
    let mut dlls: Vec<_> = all_files(bin_dir)?
        .into_iter()
        .filter(|path| is_extra_runtime_dll(path))
        .collect();
    dlls.sort();
    Ok(dlls)
}

fn is_extra_runtime_dll(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".dll") && lower != WINDOWS_THUMBNAILER_DLL
}

fn render_share_components(stage: &Path, resources: &Path) -> BuildResult<String> {
    let mut body = render_doc_icon_components(resources);
    body.push_str(&render_staged_share_files(stage)?);
    Ok(format!(
        "    <ComponentGroup Id=\"ShareResources\" Directory=\"ShareAppDir\">\n{body}    </ComponentGroup>\n"
    ))
}

fn render_doc_icon_components(resources: &Path) -> String {
    let res = resources.display();
    let mut out = String::new();
    for (ext, _, _) in DOC_TYPES {
        out.push_str(&format!(
            "      <Component Id=\"DocIconComp_{ext}\" Subdirectory=\"icons\\documents\" Guid=\"*\">\n\
                     <File Id=\"DocIcon_{ext}\" Source=\"{res}\\icons\\documents\\{ext}.ico\" KeyPath=\"yes\" />\n\
                   </Component>\n"
        ));
    }
    out
}

fn render_staged_share_files(stage: &Path) -> BuildResult<String> {
    let share_src = stage.join("share/oblikovati-rust");
    if !share_src.is_dir() {
        return Ok(String::new());
    }
    let mut out = String::new();
    for (idx, file) in all_files(&share_src)?.iter().enumerate() {
        let rel = relative_name(&share_src, file)?;
        if is_doc_icon_rel(&rel) {
            continue;
        }
        out.push_str(&format_share_file_component(idx, file, &rel));
    }
    Ok(out)
}

fn is_doc_icon_rel(rel: &str) -> bool {
    rel.starts_with("icons/documents/") && rel.ends_with(".ico")
}

fn format_share_file_component(idx: usize, file: &Path, rel: &str) -> String {
    let subdir_attr = match Path::new(rel).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            format!(
                " Subdirectory=\"{}\"",
                parent.to_string_lossy().replace('/', "\\")
            )
        }
        _ => String::new(),
    };
    format!(
        "      <Component Id=\"ShareRes_{idx}\"{subdir_attr} Guid=\"*\">\n\
                 <File Id=\"ShareResFile_{idx}\" Source=\"{}\" KeyPath=\"yes\" />\n\
               </Component>\n",
        file.display()
    )
}

fn render_start_menu(id: ChannelIdentity) -> String {
    format!(
        "    <ComponentGroup Id=\"StartMenuShortcuts\" Directory=\"AppMenuFolder\">\n\
               <Component Id=\"AppStartMenuShortcut\" Guid=\"*\">\n\
                 <Shortcut Id=\"OblikovatiStartShortcut\" Name=\"{name}\" Description=\"{name} Parametric CAD\" Target=\"[#OblikovatiGuiExe]\" WorkingDirectory=\"BinDir\" Icon=\"OblikovatiAppIcon\" />\n\
                 <RemoveFolder Id=\"RemoveAppMenuFolder\" Directory=\"AppMenuFolder\" On=\"uninstall\" />\n\
                 <RegistryValue Root=\"HKMU\" Key=\"Software\\Oblikovati\\{pkg}\" Name=\"StartMenuShortcut\" Type=\"integer\" Value=\"1\" KeyPath=\"yes\" />\n\
               </Component>\n\
             </ComponentGroup>\n",
        name = id.display_name,
        pkg = id.package_name,
    )
}

fn wix_arch(target: &str) -> BuildResult<&'static str> {
    match target {
        "x86_64-pc-windows-msvc" => Ok("x64"),
        "aarch64-pc-windows-msvc" => Ok("arm64"),
        other => Err(format!(
            "Windows MSI target {other:?}: expected x86_64 or aarch64 windows-msvc"
        )),
    }
}

fn render_doc_registrations() -> String {
    let mut out = String::new();
    for (ext, prog_id, label) in DOC_TYPES {
        out.push_str(&format!(
            "        <RegistryValue Root=\"HKMU\" Key=\"Software\\Classes\\.{ext}\" Value=\"{prog_id}\" Type=\"string\" />\n\
                     <RegistryValue Root=\"HKMU\" Key=\"Software\\Classes\\.{ext}\\ShellEx\\{SHELL_THUMB_HANDLER_GUID}\" Value=\"{THUMBNAIL_CLSID}\" Type=\"string\" />\n\
                     <RegistryValue Root=\"HKMU\" Key=\"Software\\Classes\\{prog_id}\" Value=\"{label}\" Type=\"string\" />\n\
                     <RegistryValue Root=\"HKMU\" Key=\"Software\\Classes\\{prog_id}\\DefaultIcon\" Value=\"[#DocIcon_{ext}],0\" Type=\"string\" />\n\
                     <RegistryValue Root=\"HKMU\" Key=\"Software\\Classes\\{prog_id}\\shell\\open\\command\" Value='\"[BinDir]{GUI_BINARY}.exe\" \"%1\"' Type=\"string\" />\n"
        ));
    }
    out
}
