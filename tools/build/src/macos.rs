// SPDX-License-Identifier: GPL-2.0-only
// Native dependency relocation replaces the Go cgo packaging path from aa8297d1 (#3560).

#[cfg(test)]
use crate::macos_plist::plist;
pub(crate) use crate::macos_plist::short_version;
use crate::macos_plist::{THUMB_EXT_NAME, thumbnail_extension_plist};
use crate::{
    channel::Channel,
    executable_names::MACOS_THUMBNAILER_LIB,
    packaging::{copy_file, copy_tree},
    platform::Platform,
    process::{BuildResult, Runner, execute},
    tree::{all_files as source_files, relative_name, write_text},
};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

const THUMB_EXT_BUNDLE: &str = "OblikovatiThumbnailExtension.appex";
const SWIFTC_FRAMEWORKS: &[&str] = &[
    "-framework",
    "QuickLookThumbnailing",
    "-framework",
    "CoreGraphics",
    "-framework",
    "Foundation",
    "-Xlinker",
    "-e",
    "-Xlinker",
    "_NSExtensionMain",
];

pub(crate) fn stage_libraries(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    stage: &Path,
) -> BuildResult<()> {
    copy_homebrew_dylibs(root, runner, stage)?;
    build_thumbnail_extension(root, runner, platform, stage)?;
    relocate(
        root,
        runner,
        &stage.join("bin"),
        &stage.join("lib"),
        "@executable_path/../lib",
    )
}

fn copy_homebrew_dylibs(root: &Path, runner: &dyn Runner, stage: &Path) -> BuildResult<()> {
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
    Ok(())
}

/// Compile `ThumbnailProvider.swift` + `liboblikovati_thumbnailer.a` into the Quick Look `.appex` binary.
pub(crate) fn build_thumbnail_extension(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    stage: &Path,
) -> BuildResult<PathBuf> {
    let static_lib = require_staged_thumbnail_lib(stage)?;
    let out_bin = appex_binary_path(stage);
    ensure_parent_dir(&out_bin)?;
    invoke_swiftc_thumbnail_ext(root, runner, platform.target, &static_lib, &out_bin)?;
    fs::remove_file(&static_lib)
        .map_err(|err| format!("remove {}: {err}", static_lib.display()))?;
    Ok(out_bin)
}

fn require_staged_thumbnail_lib(stage: &Path) -> BuildResult<PathBuf> {
    let static_lib = stage.join("lib").join(MACOS_THUMBNAILER_LIB);
    if !static_lib.is_file() {
        return Err(format!(
            "staged thumbnailer {}: expected static library for Quick Look extension",
            static_lib.display()
        ));
    }
    Ok(static_lib)
}

fn appex_binary_path(stage: &Path) -> PathBuf {
    stage
        .join("PlugIns")
        .join(THUMB_EXT_BUNDLE)
        .join("Contents/MacOS")
        .join(THUMB_EXT_NAME)
}

fn invoke_swiftc_thumbnail_ext(
    root: &Path,
    runner: &dyn Runner,
    target: &str,
    static_lib: &Path,
    out_bin: &Path,
) -> BuildResult<()> {
    let args = swiftc_thumbnail_args(root, swift_macos_target(target)?, static_lib, out_bin);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    execute(runner, root, &refs)
}

fn swiftc_thumbnail_args(
    root: &Path,
    swift_target: &str,
    static_lib: &Path,
    out_bin: &Path,
) -> Vec<String> {
    let mut args = vec!["swiftc".into(), "-target".into(), swift_target.into()];
    args.extend(["-parse-as-library", "-module-name", THUMB_EXT_NAME].map(str::to_owned));
    args.extend(swiftc_input_args(root, static_lib));
    args.extend(SWIFTC_FRAMEWORKS.iter().map(|s| (*s).to_owned()));
    args.extend(["-o".into(), out_bin.to_string_lossy().into_owned()]);
    args
}

fn swiftc_input_args(root: &Path, static_lib: &Path) -> [String; 4] {
    let ext = root.join("packaging/macos/ThumbnailExtension");
    [
        "-import-objc-header".into(),
        ext.join("oblikovati_thumbnailer.h")
            .to_string_lossy()
            .into_owned(),
        ext.join("ThumbnailProvider.swift")
            .to_string_lossy()
            .into_owned(),
        static_lib.to_string_lossy().into_owned(),
    ]
}

fn swift_macos_target(target: &str) -> BuildResult<&'static str> {
    match target {
        "x86_64-apple-darwin" => Ok("x86_64-apple-macos13.0"),
        "aarch64-apple-darwin" => Ok("arm64-apple-macos13.0"),
        other => Err(format!(
            "macOS target {other:?}: expected x86_64 or aarch64 apple-darwin"
        )),
    }
}

fn ensure_parent_dir(path: &Path) -> BuildResult<()> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", parent.display()))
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
    let mut pending = collect_relocatable(binaries, libraries)?;
    let mut seen = BTreeSet::new();
    while let Some(binary) = pending.pop() {
        if seen.insert(binary.clone()) {
            relocate_one(root, runner, &binary, libraries, rpath, &mut pending)?;
        }
    }
    Ok(())
}

fn collect_relocatable(binaries: &Path, libraries: &Path) -> BuildResult<Vec<PathBuf>> {
    let mut items = source_files(binaries)?;
    let dylibs = source_files(libraries)?
        .into_iter()
        .filter(|p| p.extension().is_none_or(|ext| ext != "a"));
    items.extend(dylibs);
    Ok(items)
}

fn relocate_one(
    root: &Path,
    runner: &dyn Runner,
    binary: &Path,
    libraries: &Path,
    rpath: &str,
    pending: &mut Vec<PathBuf>,
) -> BuildResult<()> {
    let output = runner.output(root, "otool", &["-L", &binary.to_string_lossy()])?;
    for dependency in linked_paths(&output)
        .iter()
        .filter(|path| bundled_dependency(path))
    {
        let staged = relocate_dependency(root, runner, binary, dependency, libraries)?;
        pending.push(staged);
    }
    set_install_paths(root, runner, binary, libraries, rpath)
}

fn relocate_dependency(
    root: &Path,
    runner: &dyn Runner,
    binary: &Path,
    dependency: &str,
    libraries: &Path,
) -> BuildResult<PathBuf> {
    let base = Path::new(dependency)
        .file_name()
        .ok_or_else(|| format!("dylib path {dependency:?}: expected a filename"))?;
    let dest = libraries.join(base);
    if !dest.is_file() {
        copy_file(Path::new(dependency), &dest)?;
    }
    rewrite_dylib_ref(root, runner, binary, dependency, &base.to_string_lossy())?;
    Ok(dest)
}

fn rewrite_dylib_ref(
    root: &Path,
    runner: &dyn Runner,
    binary: &Path,
    dependency: &str,
    basename: &str,
) -> BuildResult<()> {
    let replacement = format!("@rpath/{basename}");
    let bin_s = binary.to_string_lossy();
    let args = [
        "install_name_tool",
        "-change",
        dependency,
        &replacement,
        &bin_s,
    ];
    execute(runner, root, &args)
}

fn set_install_paths(
    root: &Path,
    runner: &dyn Runner,
    binary: &Path,
    libraries: &Path,
    rpath: &str,
) -> BuildResult<()> {
    let is_lib = binary.starts_with(libraries);
    if is_lib {
        set_dylib_id(root, runner, binary)?;
    }
    let wanted = if is_lib { "@loader_path" } else { rpath };
    ensure_rpath(root, runner, binary, wanted)
}

fn set_dylib_id(root: &Path, runner: &dyn Runner, binary: &Path) -> BuildResult<()> {
    let name = binary.file_name().unwrap_or_default().to_string_lossy();
    let id = format!("@rpath/{name}");
    let bin_str = binary.to_string_lossy();
    execute(runner, root, &["install_name_tool", "-id", &id, &bin_str])
}

fn ensure_rpath(root: &Path, runner: &dyn Runner, binary: &Path, wanted: &str) -> BuildResult<()> {
    let bin_str = binary.to_string_lossy();
    let commands = runner.output(root, "otool", &["-l", &bin_str])?;
    if commands.contains(wanted) {
        return Ok(());
    }
    execute(
        runner,
        root,
        &["install_name_tool", "-add_rpath", wanted, &bin_str],
    )
}

pub(crate) fn merge(
    root: &Path,
    runner: &dyn Runner,
    intel: &Path,
    arm: &Path,
    output: &Path,
) -> BuildResult<()> {
    let intel_names = file_inventory(intel)?;
    if intel_names != file_inventory(arm)? {
        return Err("macOS stages: expected identical Intel and ARM file inventories".into());
    }
    copy_tree(arm, output)?;
    for name in intel_names {
        merge_entry(root, runner, intel, arm, output, &name)?;
    }
    Ok(())
}

fn file_inventory(directory: &Path) -> BuildResult<BTreeSet<String>> {
    source_files(directory)?
        .iter()
        .map(|file| relative_name(directory, file))
        .collect()
}

fn merge_entry(
    root: &Path,
    runner: &dyn Runner,
    intel: &Path,
    arm: &Path,
    output: &Path,
    name: &str,
) -> BuildResult<()> {
    let (in_i, in_a, out) = (intel.join(name), arm.join(name), output.join(name));
    if is_macho_path(name) {
        return lipo_universal(root, runner, &in_i, &in_a, &out);
    }
    if fs::read(in_i).ok() != fs::read(in_a).ok() {
        return Err(format!(
            "macOS resource {name}: expected identical architecture-independent bytes"
        ));
    }
    Ok(())
}

fn lipo_universal(
    root: &Path,
    runner: &dyn Runner,
    intel: &Path,
    arm: &Path,
    output: &Path,
) -> BuildResult<()> {
    let (i, a, o) = (
        intel.to_string_lossy(),
        arm.to_string_lossy(),
        output.to_string_lossy(),
    );
    execute(runner, root, &["lipo", "-create", &i, &a, "-output", &o])?;
    execute(
        runner,
        root,
        &["lipo", &o, "-verify_arch", "x86_64", "arm64"],
    )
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
) -> BuildResult<PathBuf> {
    crate::platform::validate_version(version)?;
    let app_name = Channel::from_version(version).identity().macos_app_name;
    let app = root.join("dist").join(app_name);
    if app.exists() {
        return Err(format!("{}: expected a new app bundle", app.display()));
    }
    copy_stage_into_app(stage, &app)?;
    let epoch = runner.output(root, "git", &["show", "-s", "--format=%ct", "HEAD"])?;
    write_app_metadata(&app, version, epoch.trim())?;
    let (mac, fw) = (app.join("Contents/MacOS"), app.join("Contents/Frameworks"));
    relocate(root, runner, &mac, &fw, "@executable_path/../Frameworks")?;
    ensure_vulkan_unversioned_dylib(&fw)?;
    Ok(app)
}

fn ensure_vulkan_unversioned_dylib(frameworks: &Path) -> BuildResult<()> {
    let versioned = frameworks.join("libvulkan.1.dylib");
    let unversioned = frameworks.join("libvulkan.dylib");
    if !versioned.is_file() || unversioned.exists() {
        return Ok(());
    }
    // `ash::Entry::load` opens `libvulkan.dylib` on macOS; copy instead of symlink so DMG/PKG tree copies stay regular files.
    copy_file(&versioned, &unversioned)
}

fn write_app_metadata(app: &Path, version: &str, epoch: &str) -> BuildResult<()> {
    let info = crate::macos_plist::plist(version, epoch)?;
    write_text(&app.join("Contents/Info.plist"), &info)?;
    let ext_plist = app
        .join("Contents/PlugIns")
        .join(THUMB_EXT_BUNDLE)
        .join("Contents/Info.plist");
    write_text(&ext_plist, &thumbnail_extension_plist(version, epoch)?)?;
    write_text(
        &app.join("Contents/Resources/vulkan/icd.d/MoltenVK_icd.json"),
        "{\"file_format_version\":\"1.0.0\",\"ICD\":{\"library_path\":\"../../../Frameworks/libMoltenVK.dylib\",\"api_version\":\"1.4.0\",\"is_portability_driver\":true}}\n",
    )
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

#[cfg(test)]
#[path = "macos_tests.rs"]
mod tests;
