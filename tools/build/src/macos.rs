// SPDX-License-Identifier: GPL-2.0-only
// Native dependency relocation replaces the Go cgo packaging path from aa8297d1 (#3560).

use crate::channel::Channel;
use crate::executable_names::GUI_BINARY;
use crate::{
    packaging::{copy_file, copy_tree},
    process::{BuildResult, Runner, execute},
    tree::{all_files as source_files, relative_name, write_text},
};
use std::{collections::BTreeSet, fs, path::Path};

pub(crate) fn stage_libraries(root: &Path, runner: &dyn Runner, stage: &Path) -> BuildResult<()> {
    for (formula, name) in [
        ("vulkan-loader", "libvulkan.1.dylib"),
        ("molten-vk", "libMoltenVK.dylib"),
        ("glfw", "libglfw.3.dylib"),
    ] {
        let prefix = runner.output(root, "brew", &["--prefix", formula])?;
        copy_file(
            &Path::new(prefix.trim()).join("lib").join(name),
            &stage.join("lib").join(name),
        )?;
    }
    relocate(
        root,
        runner,
        &stage.join("bin"),
        &stage.join("lib"),
        "@executable_path/../lib",
    )
}

fn linked_paths(output: &str) -> Vec<String> {
    output
        .lines()
        .skip(1)
        .map(str::trim)
        .filter_map(|line| line.split_once(" ("))
        .map(|(path, _)| path.to_owned())
        .collect()
}

fn bundled_dependency(path: &str) -> bool {
    !path.starts_with("/usr/lib/") && !path.starts_with("/System/Library/")
}

fn relocate(
    root: &Path,
    runner: &dyn Runner,
    binaries: &Path,
    libraries: &Path,
    rpath: &str,
) -> BuildResult<()> {
    let mut pending = source_files(binaries)?;
    pending.extend(source_files(libraries)?);
    let mut seen = BTreeSet::new();
    while let Some(binary) = pending.pop() {
        if !seen.insert(binary.clone()) {
            continue;
        }
        let output = runner.output(root, "otool", &["-L", &binary.to_string_lossy()])?;
        for dependency in linked_paths(&output)
            .iter()
            .filter(|path| bundled_dependency(path))
        {
            let staged = relocate_dependency(root, runner, &binary, dependency, libraries)?;
            pending.push(staged);
        }
        set_install_paths(root, runner, &binary, libraries, rpath)?;
    }
    Ok(())
}

fn relocate_dependency(
    root: &Path,
    runner: &dyn Runner,
    binary: &Path,
    dependency: &str,
    libraries: &Path,
) -> BuildResult<std::path::PathBuf> {
    let basename = Path::new(dependency)
        .file_name()
        .ok_or_else(|| format!("dylib path {dependency:?}: expected a filename"))?;
    let destination = libraries.join(basename);
    if !destination.is_file() {
        copy_file(Path::new(dependency), &destination)?;
    }
    let replacement = format!("@rpath/{}", basename.to_string_lossy());
    execute(
        runner,
        root,
        &[
            "install_name_tool",
            "-change",
            dependency,
            &replacement,
            &binary.to_string_lossy(),
        ],
    )?;
    Ok(destination)
}

fn set_install_paths(
    root: &Path,
    runner: &dyn Runner,
    binary: &Path,
    libraries: &Path,
    rpath: &str,
) -> BuildResult<()> {
    let library = binary.starts_with(libraries);
    if library {
        let name = binary.file_name().unwrap_or_default().to_string_lossy();
        execute(
            runner,
            root,
            &[
                "install_name_tool",
                "-id",
                &format!("@rpath/{name}"),
                &binary.to_string_lossy(),
            ],
        )?;
    }
    let wanted = if library { "@loader_path" } else { rpath };
    let commands = runner.output(root, "otool", &["-l", &binary.to_string_lossy()])?;
    if !commands.contains(wanted) {
        execute(
            runner,
            root,
            &[
                "install_name_tool",
                "-add_rpath",
                wanted,
                &binary.to_string_lossy(),
            ],
        )?;
    }
    Ok(())
}

pub(crate) fn merge(
    root: &Path,
    runner: &dyn Runner,
    intel: &Path,
    arm: &Path,
    output: &Path,
) -> BuildResult<()> {
    let names = |directory: &Path| -> BuildResult<BTreeSet<String>> {
        source_files(directory)?
            .iter()
            .map(|file| relative_name(directory, file))
            .collect()
    };
    let intel_names = names(intel)?;
    if intel_names != names(arm)? {
        return Err("macOS stages: expected identical Intel and ARM file inventories".into());
    }
    copy_tree(arm, output)?;
    for name in intel_names {
        if is_macho_path(&name) {
            execute(
                runner,
                root,
                &[
                    "lipo",
                    "-create",
                    &intel.join(&name).to_string_lossy(),
                    &arm.join(&name).to_string_lossy(),
                    "-output",
                    &output.join(&name).to_string_lossy(),
                ],
            )?;
            execute(
                runner,
                root,
                &[
                    "lipo",
                    "-verify_arch",
                    "x86_64",
                    "arm64",
                    &output.join(&name).to_string_lossy(),
                ],
            )?;
        } else if fs::read(intel.join(&name)).ok() != fs::read(arm.join(&name)).ok() {
            return Err(format!(
                "macOS resource {name}: expected identical architecture-independent bytes"
            ));
        }
    }
    Ok(())
}

fn is_macho_path(name: &str) -> bool {
    name.starts_with("bin/")
        || name.starts_with("lib/")
        || (name.starts_with("PlugIns/")
            && (name.contains("/Contents/MacOS/") || name.ends_with(".dylib")))
}

pub(crate) fn assemble(
    root: &Path,
    runner: &dyn Runner,
    stage: &Path,
    version: &str,
) -> BuildResult<std::path::PathBuf> {
    crate::platform::validate_version(version)?;
    let identity = Channel::from_version(version).identity();
    let app = root.join("dist").join(identity.macos_app_name);
    if app.exists() {
        return Err(format!("{}: expected a new app bundle", app.display()));
    }
    copy_stage_into_app(stage, &app)?;
    let epoch = runner.output(root, "git", &["show", "-s", "--format=%ct", "HEAD"])?;
    write_text(
        &app.join("Contents/Info.plist"),
        &plist(version, epoch.trim())?,
    )?;
    write_text(
        &app.join("Contents/Resources/vulkan/icd.d/MoltenVK_icd.json"),
        "{\"file_format_version\":\"1.0.0\",\"ICD\":{\"library_path\":\"../../../Frameworks/libMoltenVK.dylib\",\"api_version\":\"1.2.0\"}}\n",
    )?;
    relocate(
        root,
        runner,
        &app.join("Contents/MacOS"),
        &app.join("Contents/Frameworks"),
        "@executable_path/../Frameworks",
    )?;
    Ok(app)
}

fn copy_stage_into_app(stage: &Path, app: &Path) -> BuildResult<()> {
    copy_tree(&stage.join("bin"), &app.join("Contents/MacOS"))?;
    copy_tree(&stage.join("lib"), &app.join("Contents/Frameworks"))?;
    copy_tree(
        &stage.join("share/oblikovati-rust"),
        &app.join("Contents/Resources"),
    )?;
    let plugins = stage.join("PlugIns");
    if plugins.is_dir() {
        copy_tree(&plugins, &app.join("Contents/PlugIns"))?;
    }
    for name in ["LICENSE", "release-manifest.json"] {
        copy_file(
            &stage.join(name),
            &app.join("Contents/Resources").join(name),
        )?;
    }
    Ok(())
}

/// Convert a release version (e.g. `0.0015400.1.0-nightly.26101012`) into an Apple 3-part short version (`0.15400.1`).
pub(crate) fn short_version(version: &str) -> BuildResult<String> {
    let base = version.split('-').next().unwrap_or(version);
    let parts: Vec<u64> = base
        .split('.')
        .take(3)
        .map(|part| {
            part.parse::<u64>()
                .map_err(|err| format!("version {version:?}: invalid numeric component: {err}"))
        })
        .collect::<BuildResult<_>>()?;
    if parts.len() < 3 {
        return Err(format!(
            "version {version:?}: expected at least three numeric components"
        ));
    }
    Ok(format!("{}.{}.{}", parts[0], parts[1], parts[2]))
}

const DOC_TYPES: &[(&str, &str, &str)] = &[
    ("opd", "org.oblikovati.part", "Oblikovati Part Document"),
    (
        "oad",
        "org.oblikovati.assembly",
        "Oblikovati Assembly Document",
    ),
    (
        "odd",
        "org.oblikovati.drawing",
        "Oblikovati Drawing Document",
    ),
    (
        "ord",
        "org.oblikovati.presentation",
        "Oblikovati Presentation Document",
    ),
    (
        "oif",
        "org.oblikovati.ifeature",
        "Oblikovati iFeature Document",
    ),
    ("obk", "org.oblikovati.legacy", "Oblikovati Legacy Document"),
];

fn plist_document_types() -> String {
    let mut out = String::from("<key>CFBundleDocumentTypes</key><array>\n");
    for (ext, uti, desc) in DOC_TYPES {
        out.push_str(&format!(
            "<dict><key>CFBundleTypeName</key><string>{desc}</string>\
<key>CFBundleTypeIconFile</key><string>icons/documents/{ext}</string>\
<key>CFBundleTypeRole</key><string>Editor</string>\
<key>LSHandlerRank</key><string>Owner</string>\
<key>LSItemContentTypes</key><array><string>{uti}</string></array></dict>\n"
        ));
    }
    out.push_str("</array>\n");
    out
}

fn plist_exported_utis() -> String {
    let mut out = String::from("<key>UTExportedTypeDeclarations</key><array>\n");
    for (ext, uti, desc) in DOC_TYPES {
        out.push_str(&format!(
            "<dict><key>UTTypeIdentifier</key><string>{uti}</string>\
<key>UTTypeDescription</key><string>{desc}</string>\
<key>UTTypeIconFile</key><string>icons/documents/{ext}</string>\
<key>UTTypeConformsTo</key><array><string>public.data</string><string>public.yaml</string></array>\
<key>UTTypeTagSpecification</key><dict><key>public.filename-extension</key><array><string>{ext}</string></array></dict></dict>\n"
        ));
    }
    out.push_str("</array>\n");
    out
}

fn apple_build_number(epoch: &str) -> BuildResult<String> {
    let minutes = epoch
        .parse::<u64>()
        .map_err(|error| format!("commit time {epoch:?}: expected UNIX seconds: {error}"))?
        / 60;
    if minutes >= 100_000_000 {
        return Err(format!(
            "commit minutes {minutes}: expected an Apple build number below 100000000"
        ));
    }
    Ok(format!(
        "{}.{}.{}",
        minutes / 10000,
        (minutes / 100) % 100,
        minutes % 100
    ))
}

fn plist(version: &str, epoch: &str) -> BuildResult<String> {
    let identity = Channel::from_version(version).identity();
    let short = short_version(version)?;
    let build = apple_build_number(epoch)?;
    let doc_types = plist_document_types();
    let utis = plist_exported_utis();
    Ok(format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\"><dict>\n\
<key>CFBundleExecutable</key><string>{GUI_BINARY}</string>\n\
<key>CFBundleIdentifier</key><string>{}</string>\n\
<key>CFBundleName</key><string>{}</string>\n\
<key>CFBundleIconFile</key><string>icons/Oblikovati</string>\n\
<key>CFBundlePackageType</key><string>APPL</string>\n\
<key>CFBundleShortVersionString</key><string>{short}</string>\n\
<key>CFBundleVersion</key><string>{build}</string>\n\
<key>OblikovatiProductVersion</key><string>{version}</string>\n\
<key>LSMinimumSystemVersion</key><string>11.0</string>\n\
<key>NSHighResolutionCapable</key><true/>\n\
{doc_types}{utis}</dict></plist>\n",
        identity.macos_bundle_id, identity.display_name
    ))
}

#[cfg(test)]
#[path = "macos_tests.rs"]
mod tests;
