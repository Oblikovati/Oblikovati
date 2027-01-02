// SPDX-License-Identifier: GPL-2.0-only

use crate::executable_names::{
    CLI_BINARY, CLI_PACKAGE, GUI_BINARY, GUI_PACKAGE, THUMBNAILER_BINARY, THUMBNAILER_PACKAGE,
    binary_filename, thumbnailer_artifact,
};
use crate::{
    display_broker::{self, DisplayCommand},
    distribution::{new_manifest, sha256},
    platform::{Platform, platform, validate_version},
    process::{BuildResult, Runner},
    release_config::ReleaseConfig,
    tree::{all_files as source_files, relative_name, write_text},
};
use std::{
    fs,
    path::{Component, Path, PathBuf},
};

pub(crate) const REQUIRED_RESOURCES: &[&str] = &[
    "icons/oblikovati.svg",
    "icons/oblikovati.png",
    "icons/oblikovati.ico",
    "icons/Oblikovati.icns",
    "icons/hicolor/256x256/apps/oblikovati.png",
    "icons/hicolor/scalable/apps/oblikovati.svg",
    "icons/documents/opd.svg",
    "icons/documents/oad.svg",
    "icons/documents/odd.svg",
    "icons/documents/ord.svg",
    "icons/documents/oif.svg",
    "icons/documents/obk.svg",
    "fonts",
    "shaders",
    "templates",
    "catalogs",
    "NOTICES",
    "linux/org.oblikovati.Oblikovati.desktop",
    "linux/org.oblikovati.xml",
    "linux/oblikovati.thumbnailer",
    "linux/org.oblikovati.Oblikovati.metainfo.xml",
    "linux/oblikovati-release.asc",
];

pub(crate) fn resources(root: &Path, config: &ReleaseConfig) -> BuildResult<PathBuf> {
    let relative = validate_resources_path(&config.product.resources)?;
    let directory = root.join(relative);
    verify_required_resources(&directory)?;
    Ok(directory)
}

fn validate_resources_path(raw: &str) -> BuildResult<&Path> {
    let relative = Path::new(raw);
    let invalid = relative.as_os_str().is_empty()
        || relative
            .components()
            .any(|component| !matches!(component, Component::Normal(_)));
    if invalid {
        return Err(format!(
            "resources {raw:?}: expected a relative path inside the repository"
        ));
    }
    Ok(relative)
}

fn verify_required_resources(directory: &Path) -> BuildResult<()> {
    for required in REQUIRED_RESOURCES {
        let path = directory.join(required);
        if !path.exists() || source_files(&path)?.is_empty() {
            return Err(format!(
                "resource {}: required nonempty application resource is missing",
                path.display()
            ));
        }
    }
    Ok(())
}

pub(crate) fn copy_tree(source: &Path, destination: &Path) -> BuildResult<()> {
    for file in source_files(source)? {
        let relative = relative_name(source, &file)?;
        copy_file(&file, &destination.join(relative))?;
    }
    Ok(())
}

pub(crate) fn copy_file(source: &Path, destination: &Path) -> BuildResult<()> {
    sha256(source)?;
    let parent = destination
        .parent()
        .ok_or_else(|| format!("{}: expected a parent directory", destination.display()))?;
    fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    fs::copy(source, destination).map_err(|error| {
        format!(
            "copy {} to {}: {error}",
            source.display(),
            destination.display()
        )
    })?;
    Ok(())
}

pub(crate) fn build_product(
    root: &Path,
    runner: &dyn Runner,
    config: &ReleaseConfig,
    target: &str,
    version: &str,
) -> BuildResult<Platform> {
    validate_version(version)?;
    let platform = platform(target)?;
    let manifest_path = write_build_manifest(root, runner, config, version)?;
    let epoch = runner.output(root, "git", &["show", "-s", "--format=%ct", "HEAD"])?;
    let pairs = collect_build_env(&manifest_path, epoch.trim());
    let env: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (*k, v.as_str())).collect();
    build_application_bins(root, runner, platform, &env)?;
    build_thumbnailer(root, runner, platform, &env)?;
    Ok(platform)
}

const OPTIONAL_BUILD_ENV_KEYS: &[&str] = &[
    "OBLIKOVATI_RELEASE_PUBKEY_HEX",
    "OBLIKOVATI_RELEASE_SECONDARY_PUBKEY_HEX",
    "OBLIKOVATI_MACOS_TEAM_ID",
    "OBLIKOVATI_WINDOWS_PUBLISHER",
    "OBLIKOVATI_WINDOWS_CERT_THUMBPRINT",
];

fn collect_build_env(manifest_path: &Path, epoch: &str) -> Vec<(&'static str, String)> {
    let manifest = manifest_path.to_string_lossy().into_owned();
    let mut pairs = vec![
        ("OBLIKOVATI_BUILD_MANIFEST", manifest),
        ("SOURCE_DATE_EPOCH", epoch.to_owned()),
    ];
    for &key in OPTIONAL_BUILD_ENV_KEYS {
        if let Ok(val) = std::env::var(key)
            && !val.trim().is_empty()
        {
            pairs.push((key, val));
        }
    }
    pairs
}

fn write_build_manifest(
    root: &Path,
    runner: &dyn Runner,
    config: &ReleaseConfig,
    version: &str,
) -> BuildResult<PathBuf> {
    let manifest = new_manifest(root, runner, config.clone(), version)?;
    let path = root.join("target/release-build.json");
    let json = serde_json::to_string_pretty(&manifest).map_err(|error| error.to_string())?;
    write_text(&path, &json)?;
    Ok(path)
}

fn build_application_bins(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    env: &[(&str, &str)],
) -> BuildResult<()> {
    let mut args = vec![
        "build",
        "--locked",
        "--release",
        "--target",
        platform.target,
    ];
    args.extend(["-p", CLI_PACKAGE, "--bin", CLI_BINARY]);
    if platform.head {
        args.extend(["-p", GUI_PACKAGE, "--bin", GUI_BINARY]);
    }
    print!("{}", runner.output_env(root, "cargo", &args, env)?);
    Ok(())
}

fn build_thumbnailer(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    env: &[(&str, &str)],
) -> BuildResult<()> {
    let flags = thumbnailer_cargo_flags(platform.target);
    let mut args = vec![
        "build",
        "--locked",
        "--release",
        "--target",
        platform.target,
    ];
    args.extend(["-p", THUMBNAILER_PACKAGE]);
    args.extend_from_slice(flags);
    print!("{}", runner.output_env(root, "cargo", &args, env)?);
    Ok(())
}

fn thumbnailer_cargo_flags(target: &str) -> &'static [&'static str] {
    if target.contains("linux") {
        &["--bin", THUMBNAILER_BINARY]
    } else {
        &["--lib"]
    }
}

pub(crate) fn stage_product(
    root: &Path,
    config: &ReleaseConfig,
    platform: Platform,
) -> BuildResult<PathBuf> {
    let stage = root.join("target/package").join(platform.target);
    reset_stage(&stage)?;
    stage_release_binaries(root, platform, &stage)?;
    copy_file(&root.join("LICENSE"), &stage.join("LICENSE"))?;
    copy_file(
        &root.join("target/release-build.json"),
        &stage.join("release-manifest.json"),
    )?;
    copy_tree(
        &resources(root, config)?,
        &stage.join("share/oblikovati-rust"),
    )?;
    Ok(stage)
}

fn reset_stage(stage: &Path) -> BuildResult<()> {
    if !stage.exists() {
        return Ok(());
    }
    fs::remove_dir_all(stage)
        .map_err(|error| format!("clear generated stage {}: {error}", stage.display()))
}

fn stage_release_binaries(root: &Path, platform: Platform, stage: &Path) -> BuildResult<()> {
    let release_dir = root.join("target").join(platform.target).join("release");
    let count = if platform.head { 2 } else { 1 };
    for name in [CLI_BINARY, GUI_BINARY].iter().take(count) {
        let binary = binary_filename(name, platform.target);
        copy_file(&release_dir.join(&binary), &stage.join("bin").join(binary))?;
    }
    let (subdir, thumb_file) = thumbnailer_artifact(platform.target);
    copy_file(
        &release_dir.join(thumb_file),
        &stage.join(subdir).join(thumb_file),
    )
}

pub(crate) fn smoke(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    installed: &Path,
    version: &str,
) -> BuildResult<()> {
    let executable = installed_cli_path(platform, installed);
    let output = runner.output(installed, &executable.to_string_lossy(), &["--version"])?;
    if !output.contains(version) {
        return Err(format!("installed version {output:?}: expected {version}"));
    }
    // The application owns this test: it must open the installed GUI and exercise C ABI add-ins.
    let script = smoke_script_path(root, platform)?;
    run_smoke_script(root, runner, platform, installed, &script)
}

fn installed_cli_path(platform: Platform, installed: &Path) -> PathBuf {
    let is_app = installed.extension().is_some_and(|ext| ext == "app");
    let dir = if is_app { "Contents/MacOS" } else { "bin" };
    installed
        .join(dir)
        .join(binary_filename(CLI_BINARY, platform.target))
}

fn smoke_script_path(root: &Path, platform: Platform) -> BuildResult<PathBuf> {
    let script = root
        .join("packaging/smoke")
        .join(format!("{}.sh", platform.target));
    if !script.is_file() {
        return Err(format!(
            "{}: required native package smoke test has not been ported",
            script.display()
        ));
    }
    Ok(script)
}

fn run_smoke_script(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    installed: &Path,
    script: &Path,
) -> BuildResult<()> {
    let args = [
        script.to_string_lossy().into_owned(),
        installed.to_string_lossy().into_owned(),
    ];
    if uses_managed_linux_smoke(root, platform) {
        return run_linux_smoke(root, runner, installed, &args);
    }
    run_direct_smoke(runner, installed, &args)
}

fn uses_managed_linux_smoke(root: &Path, platform: Platform) -> bool {
    platform.target.contains("linux") && platform.head && root.join("tools/with-xvfb.sh").is_file()
}

fn run_direct_smoke(runner: &dyn Runner, installed: &Path, args: &[String; 2]) -> BuildResult<()> {
    let env = [("XMODIFIERS", "@im=none")];
    print!(
        "{}",
        runner.output_env(installed, "bash", &[&args[0], &args[1]], &env)?
    );
    Ok(())
}

fn run_linux_smoke(
    root: &Path,
    runner: &dyn Runner,
    installed: &Path,
    args: &[String],
) -> BuildResult<()> {
    let caps = display_broker::detect_host(root);
    let sw_vk = !caps.lavapipe_icds.is_empty() && caps.explicit_vk_icd.is_none();
    let broker = display_broker::plan_single_for_host(&caps, true, sw_vk)?;
    let cmd = DisplayCommand {
        root,
        workspace: installed,
        program: "bash",
        args,
        extra_env: &[("XMODIFIERS", "@im=none")],
    };
    display_broker::stream_with_display(runner, &broker, &cmd)
}

#[cfg(test)]
#[path = "packaging_tests.rs"]
pub(crate) mod tests;
