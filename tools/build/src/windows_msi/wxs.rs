// SPDX-License-Identifier: GPL-2.0-only
//! Dual-scope WiX v4 `.wxs` generator (per-user zero-UAC default + per-machine, #4318).

use crate::{channel::Channel, platform::validate_version, process::BuildResult};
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

/// Render a complete WiX v4 `.wxs` manifest supporting per-user zero-UAC and per-machine installs.
pub(crate) fn render_wxs(
    target: &str,
    version: &str,
    stage: &Path,
    resources: &Path,
) -> BuildResult<String> {
    let id = Channel::from_version(version).identity();
    let msi_ver = msi_version(version)?;
    let arch = wix_arch(target)?;
    let doc_regs = render_doc_registrations(id.package_name);
    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Wix xmlns="http://wixtoolset.org/schemas/v4/wxs">
  <Package Name="{name}" Manufacturer="Oblikovati Project" Version="{msi_ver}" UpgradeCode="{upgrade_code}" Scope="perUserOrMachine">
    <SummaryInformation Description="{name} Parametric CAD ({arch})" />
    <MajorUpgrade Schedule="afterInstallValidate" AllowDowngrades="no" DowngradeErrorMessage="A newer version of {name} is already installed." />
    <MediaTemplate EmbedCab="yes" />
    <Property Id="ALLUSERS" Value="2" />
    <Property Id="MSIINSTALLPERUSER" Value="1" />
    <Property Id="OBLIKOVATIPRODUCTVERSION" Value="{version}" />
    <Property Id="ARPPRODUCTICON" Value="OblikovatiAppIcon" />
    <Property Id="ARPURLINFOABOUT" Value="https://github.com/Oblikovati/Oblikovati" />
    <Property Id="ARPHELPLINK" Value="https://github.com/Oblikovati/Oblikovati/issues" />
    <Icon Id="OblikovatiAppIcon" SourceFile="{res}\icons\oblikovati.ico" />
    <StandardDirectory Id="ProgramFiles64Folder">
      <Directory Id="INSTALLFOLDER" Name="{name}">
        <Directory Id="BinDir" Name="bin" />
      </Directory>
    </StandardDirectory>
    <StandardDirectory Id="ProgramMenuFolder">
      <Directory Id="AppMenuFolder" Name="{name}" />
    </StandardDirectory>
    <ComponentGroup Id="ProductComponents" Directory="BinDir">
      <Component Id="CliExecutable" Guid="*">
        <File Id="OblikovatiCliExe" Source="{stage}\bin\oblikovati-cli.exe" KeyPath="yes" />
        <Environment Id="PathEntry" Name="PATH" Value="[BinDir]" Permanent="no" Part="last" Action="set" System="no" />
      </Component>
      <Component Id="ThumbnailComDll" Guid="*">
        <File Id="ThumbProviderDll" Source="{stage}\bin\oblikovati_thumbnail_provider.dll" KeyPath="yes" />
        <RegistryValue Root="HKMU" Key="Software\Classes\CLSID\{THUMBNAIL_CLSID}" Value="Oblikovati Thumbnail Provider" Type="string" />
        <RegistryValue Root="HKMU" Key="Software\Classes\CLSID\{THUMBNAIL_CLSID}\InprocServer32" Value="[#ThumbProviderDll]" Type="string" />
        <RegistryValue Root="HKMU" Key="Software\Classes\CLSID\{THUMBNAIL_CLSID}\InprocServer32" Name="ThreadingModel" Value="Both" Type="string" />
{doc_regs}
      </Component>
    </ComponentGroup>
    <Feature Id="MainFeature" Title="{name}" Level="1">
      <ComponentGroupRef Id="ProductComponents" />
    </Feature>
  </Package>
</Wix>
"#,
        name = id.display_name,
        upgrade_code = id.windows_upgrade_code,
        res = resources.display(),
        stage = stage.display(),
    ))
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

fn render_doc_registrations(pkg_name: &str) -> String {
    let mut out = String::new();
    for (ext, prog_id, label) in DOC_TYPES {
        out.push_str(&format!(
            "        <RegistryValue Root=\"HKMU\" Key=\"Software\\Classes\\.{ext}\" Value=\"{prog_id}\" Type=\"string\" />\n\
                     <RegistryValue Root=\"HKMU\" Key=\"Software\\Classes\\.{ext}\\ShellEx\\{SHELL_THUMB_HANDLER_GUID}\" Value=\"{THUMBNAIL_CLSID}\" Type=\"string\" />\n\
                     <RegistryValue Root=\"HKMU\" Key=\"Software\\Classes\\{prog_id}\" Value=\"{label}\" Type=\"string\" />\n\
                     <RegistryValue Root=\"HKMU\" Key=\"Software\\Classes\\{prog_id}\\shell\\open\\command\" Value='\"[BinDir]{pkg_name}.exe\" \"%1\"' Type=\"string\" />\n"
        ));
    }
    out
}
