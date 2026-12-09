// SPDX-License-Identifier: GPL-2.0-only

use crate::executable_names::{CLI_BINARY, GUI_BINARY, THUMBNAILER_BINARY, binary_filename};
use crate::{
    bootstrap::download,
    distribution::sha256,
    packaging::{build_product, copy_tree, resources, smoke, stage_product},
    platform::Platform,
    process::{BuildResult, Runner, execute},
    release_config::ReleaseConfig,
    tree::write_text,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const ALL_MIME_TYPES: &str = "application/x-oblikovati-part;application/x-oblikovati-assembly;application/x-oblikovati-drawing;application/x-oblikovati-presentation;application/x-oblikovati-ifeature;application/x-oblikovati-legacy;";

pub(crate) fn package(
    root: &Path,
    runner: &dyn Runner,
    config: &ReleaseConfig,
    target: &str,
    version: &str,
    signed: bool,
) -> BuildResult<()> {
    resources(root, config)?;
    let platform = build_product(root, runner, config, target, version)?;
    let stage = stage_product(root, config, platform)?;
    native_libraries(root, runner, platform, &stage)?;
    smoke(root, runner, platform, &stage, version)?;
    if signed {
        sign_staged_platform(root, runner, target, &stage)?;
    }
    fs::create_dir_all(root.join("dist")).map_err(|error| error.to_string())?;
    cli_archive(root, runner, platform, &stage, version)?;
    emit_platform_packages(root, runner, config, platform, &stage, version, signed)
}

fn sign_staged_platform(
    root: &Path,
    runner: &dyn Runner,
    target: &str,
    stage: &Path,
) -> BuildResult<()> {
    if target.contains("apple") {
        let creds = crate::signing::credentials()?;
        return crate::signing::sign_stage(root, runner, stage, &creds);
    }
    if target.contains("windows") {
        if let Some(creds) = crate::signing::optional_windows_credentials()? {
            return crate::signing::sign_windows_tree(root, runner, stage, &creds);
        }
        return Ok(());
    }
    Ok(())
}

fn emit_platform_packages(
    root: &Path,
    runner: &dyn Runner,
    config: &ReleaseConfig,
    platform: Platform,
    stage: &Path,
    version: &str,
    signed: bool,
) -> BuildResult<()> {
    if platform.target.contains("apple") {
        return mac_stage(root, runner, platform, stage);
    }
    if platform.target.contains("linux") {
        return emit_linux_packages(root, runner, config, platform, stage, version);
    }
    if platform.target.contains("windows") {
        return emit_windows_packages(root, runner, config, platform, stage, version, signed);
    }
    Ok(())
}

fn emit_linux_packages(
    root: &Path,
    runner: &dyn Runner,
    config: &ReleaseConfig,
    platform: Platform,
    stage: &Path,
    version: &str,
) -> BuildResult<()> {
    let output = root.join("dist");
    crate::linux_pkg::build_deb(root, runner, stage, platform.target, version, &output)?;
    crate::linux_pkg::build_rpm(root, runner, stage, platform.target, version, &output)?;
    if platform.target == "x86_64-unknown-linux-gnu" && platform.head {
        return linux_image(root, runner, config, stage, version);
    }
    Ok(())
}

fn emit_windows_packages(
    root: &Path,
    runner: &dyn Runner,
    config: &ReleaseConfig,
    platform: Platform,
    stage: &Path,
    version: &str,
    signed: bool,
) -> BuildResult<()> {
    let res_dir = resources(root, config)?;
    crate::windows_msi::build_msi(root, runner, platform, stage, &res_dir, version, signed)?;
    if platform.target != "x86_64-pc-windows-msvc" || !platform.head {
        return Ok(());
    }
    let zip = root
        .join("dist")
        .join(format!("oblikovati-rust-{version}-{}.zip", platform.suffix));
    archive(root, runner, stage, &zip)
}

pub(crate) fn archive(
    root: &Path,
    runner: &dyn Runner,
    stage: &Path,
    output: &Path,
) -> BuildResult<()> {
    let _ = (root, runner);
    crate::archive::create(stage, output)
}

fn cli_archive(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    stage: &Path,
    version: &str,
) -> BuildResult<()> {
    let cli_stage = root.join("target/cli-package").join(platform.target);
    reset_dir(&cli_stage)?;
    copy_tree(stage, &cli_stage)?;
    strip_gui_from_cli_stage(&cli_stage, platform.target)?;
    let ext = if platform.target.contains("windows") {
        "zip"
    } else {
        "tar.gz"
    };
    let name = format!("oblikovati-rust-cli-{version}-{}.{ext}", platform.suffix);
    archive(root, runner, &cli_stage, &root.join("dist").join(name))
}

fn reset_dir(path: &Path) -> BuildResult<()> {
    if !path.exists() {
        return Ok(());
    }
    fs::remove_dir_all(path).map_err(|error| error.to_string())
}

fn strip_gui_from_cli_stage(cli_stage: &Path, target: &str) -> BuildResult<()> {
    let head = cli_stage
        .join("bin")
        .join(binary_filename(GUI_BINARY, target));
    if head.exists() {
        fs::remove_file(head).map_err(|error| error.to_string())?;
    }
    let plugins = cli_stage.join("PlugIns");
    if plugins.is_dir() {
        fs::remove_dir_all(plugins).map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn native_libraries(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    stage: &Path,
) -> BuildResult<()> {
    if platform.target.contains("apple") {
        return crate::macos::stage_libraries(root, runner, platform, stage);
    }
    if platform.target.contains("windows") {
        return crate::windows::bundle(root, runner, platform, stage);
    }
    // Linux CLI archives must also run outside the checkout. Bundle linked libraries
    // through linuxdeploy, not a hard-coded list of current Rust dependencies.
    crate::linux::bundle(root, runner, stage)
}

fn mac_stage(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    stage: &Path,
) -> BuildResult<()> {
    let output = root
        .join("target")
        .join(format!("macos-stage-{}.tar.gz", platform.suffix));
    archive(root, runner, stage, &output)
}

fn linux_image(
    root: &Path,
    runner: &dyn Runner,
    config: &ReleaseConfig,
    stage: &Path,
    version: &str,
) -> BuildResult<()> {
    let deploy = fetch_linuxdeploy(root, runner, config)?;
    let (appdir, desktop) = stage_appdir(root, stage)?;
    let output = root
        .join("dist")
        .join(format!("oblikovati-rust-{version}-linux-amd64.AppImage"));
    let args = linuxdeploy_arguments(&appdir, &desktop);
    run_linuxdeploy(root, runner, &deploy, &args, version, &output)?;
    sha256(&output)?;
    Ok(())
}

fn fetch_linuxdeploy(
    root: &Path,
    runner: &dyn Runner,
    config: &ReleaseConfig,
) -> BuildResult<PathBuf> {
    let deploy = root.join("target/linuxdeploy.AppImage");
    download(
        root,
        runner,
        &config.linuxdeploy.url,
        &config.linuxdeploy.sha256,
        &deploy,
    )?;
    execute(runner, root, &["chmod", "+x", &deploy.to_string_lossy()])?;
    Ok(deploy)
}

fn stage_appdir(root: &Path, stage: &Path) -> BuildResult<(PathBuf, PathBuf)> {
    let appdir = root.join("target/OblikovatiRust.AppDir");
    reset_dir(&appdir)?;
    copy_tree(stage, &appdir.join("usr"))?;
    let desktop = root.join("target/oblikovati-rust.desktop");
    let body = format!(
        "[Desktop Entry]\nType=Application\nName=Oblikovati\nExec={GUI_BINARY} %F\nIcon=oblikovati\nCategories=Graphics;3DGraphics;Engineering;\nMimeType={ALL_MIME_TYPES}\nTerminal=false\n"
    );
    write_text(&desktop, &body)?;
    Ok((appdir, desktop))
}

fn run_linuxdeploy(
    root: &Path,
    runner: &dyn Runner,
    deploy: &Path,
    args: &[String],
    version: &str,
    output: &Path,
) -> BuildResult<()> {
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let out_str = output.to_string_lossy();
    let env = [
        ("APPIMAGE_EXTRACT_AND_RUN", "1"),
        ("VERSION", version),
        ("OUTPUT", out_str.as_ref()),
    ];
    let log = runner.output_env(root, &deploy.to_string_lossy(), &refs, &env)?;
    print!("{log}");
    Ok(())
}

fn linuxdeploy_arguments(appdir: &Path, desktop: &Path) -> Vec<String> {
    let mut args = vec!["--appdir".into(), path_str(appdir)];
    for bin in [GUI_BINARY, CLI_BINARY, THUMBNAILER_BINARY] {
        args.push("--executable".into());
        args.push(path_str(&appdir.join("usr/bin").join(bin)));
    }
    args.extend([
        "--desktop-file".into(),
        path_str(desktop),
        "--icon-file".into(),
        path_str(&appdir.join("usr/share/oblikovati-rust/icons/oblikovati.png")),
        "--output".into(),
        "appimage".into(),
    ]);
    args
}

fn path_str(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
#[path = "native_package_tests.rs"]
mod tests;
