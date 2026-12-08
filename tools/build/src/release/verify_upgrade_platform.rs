// SPDX-License-Identifier: GPL-2.0-only
//! Per-OS package lifecycle and optional container verification for `verify-upgrade` (`#4320`).

use super::verify_upgrade::{UpgradePlatform, VerifyUpgradeOptions};
use crate::{
    channel::Channel,
    executable_names::THUMBNAILER_BINARY,
    process::{BuildResult, Runner, execute},
    tree::all_files,
};
use std::path::{Path, PathBuf};

/// Execute OS-specific installer/package verification; returns `true` if container checks ran.
pub(super) fn run_platform_lifecycle(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
) -> BuildResult<bool> {
    match opts.platform {
        UpgradePlatform::Linux => verify_linux_dist_packages(root, runner, opts),
        UpgradePlatform::Windows => {
            verify_windows_lifecycle(root, runner, opts)?;
            Ok(false)
        }
        UpgradePlatform::Macos => {
            verify_macos_lifecycle(root, runner, opts)?;
            Ok(false)
        }
    }
}

fn verify_linux_dist_packages(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
) -> BuildResult<bool> {
    let Some(dist) = &opts.dist_dir else {
        return Ok(false);
    };
    if !dist.is_dir() {
        return Err(format!(
            "verify-upgrade --dist {}: directory not found",
            dist.display()
        ));
    }
    let files = all_files(dist)?;
    inspect_deb_packages(root, runner, &files)?;
    inspect_rpm_packages(root, runner, &files)?;
    run_optional_container_checks(root, runner, dist, &files)
}

fn inspect_deb_packages(root: &Path, runner: &dyn Runner, files: &[PathBuf]) -> BuildResult<()> {
    for file in files.iter().filter(|f| has_ext(f, "deb")) {
        let p = file.to_string_lossy();
        execute(runner, root, &["dpkg-deb", "--info", &p])?;
        let contents = runner.output(root, "dpkg-deb", &["--contents", &p])?;
        if !contents.is_empty() && !contents.contains(THUMBNAILER_BINARY) {
            return Err(format!(
                "verify-upgrade {}: missing {THUMBNAILER_BINARY} in .deb contents",
                file.display()
            ));
        }
    }
    Ok(())
}

fn inspect_rpm_packages(root: &Path, runner: &dyn Runner, files: &[PathBuf]) -> BuildResult<()> {
    let rpms: Vec<&PathBuf> = files.iter().filter(|f| has_ext(f, "rpm")).collect();
    if rpms.is_empty() || runner.output(root, "rpm", &["--version"]).is_err() {
        return Ok(());
    }
    for file in rpms {
        let p = file.to_string_lossy();
        execute(runner, root, &["rpm", "-qpi", &p])?;
        execute(runner, root, &["rpm", "-qpl", &p])?;
    }
    Ok(())
}

fn run_optional_container_checks(
    root: &Path,
    runner: &dyn Runner,
    dist: &Path,
    files: &[PathBuf],
) -> BuildResult<bool> {
    let Some(runtime) = detect_container_runtime(root, runner) else {
        return Ok(false);
    };
    let mut ran = false;
    for (present, image, script) in container_check_plan(files) {
        if present {
            run_container_cmd(root, runner, runtime, dist, image, script)?;
            ran = true;
        }
    }
    Ok(ran)
}

fn container_check_plan(files: &[PathBuf]) -> [(bool, &'static str, &'static str); 3] {
    let has_deb = files.iter().any(|f| has_ext(f, "deb"));
    let has_rpm = files.iter().any(|f| has_ext(f, "rpm"));
    let has_aur = files
        .iter()
        .any(|f| f.file_name().is_some_and(|n| n == "PKGBUILD"));
    [
        (
            has_deb,
            "debian:bookworm-slim",
            "apt-get update && apt-get install -y /dist/*.deb",
        ),
        (has_rpm, "fedora:41", "dnf install -y /dist/*.rpm"),
        (
            has_aur,
            "archlinux:latest",
            "cd /dist && makepkg --printsrcinfo >/dev/null",
        ),
    ]
}

fn detect_container_runtime(root: &Path, runner: &dyn Runner) -> Option<&'static str> {
    ["docker", "podman"]
        .into_iter()
        .find(|&candidate| runner.output(root, candidate, &["--version"]).is_ok())
}

fn run_container_cmd(
    root: &Path,
    runner: &dyn Runner,
    runtime: &str,
    dist: &Path,
    image: &str,
    script: &str,
) -> BuildResult<()> {
    let mount = format!("{}:/dist:ro", dist.display());
    let args = [
        runtime, "run", "--rm", "-v", &mount, image, "sh", "-c", script,
    ];
    execute(runner, root, &args)
}

fn verify_windows_lifecycle(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
) -> BuildResult<()> {
    let (msi_from, msi_to) = resolve_windows_msis(opts)?;
    let (from_s, to_s) = (msi_from.to_string_lossy(), msi_to.to_string_lossy());
    execute(
        runner,
        root,
        &["msiexec", "/i", &from_s, "/qn", "MSIINSTALLPERUSER=1"],
    )?;
    execute(
        runner,
        root,
        &["msiexec", "/i", &to_s, "/qn", "MSIINSTALLPERUSER=1"],
    )?;
    execute(runner, root, &["msiexec", "/x", &to_s, "/qn"])
}

fn resolve_windows_msis(opts: &VerifyUpgradeOptions) -> BuildResult<(PathBuf, PathBuf)> {
    if let Some(dist) = &opts.dist_dir
        && let Some(found) = all_files(dist)?.into_iter().find(|f| has_ext(f, "msi"))
    {
        return Ok((found.clone(), found));
    }
    let pkg = Channel::from_version(&opts.from_version)
        .identity()
        .package_name;
    let from = opts
        .work_dir
        .join(format!("{pkg}-{}-windows-amd64.msi", opts.from_version));
    let to = opts
        .work_dir
        .join(format!("{pkg}-{}-windows-amd64.msi", opts.to_version));
    Ok((from, to))
}

fn verify_macos_lifecycle(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
) -> BuildResult<()> {
    if let Some(dist) = &opts.dist_dir {
        verify_macos_dist_bundles(root, runner, dist, &opts.work_dir)?;
    }
    if opts.signed || opts.dist_dir.is_none() {
        verify_macos_signature(root, runner, opts)?;
    }
    Ok(())
}

fn verify_macos_dist_bundles(
    root: &Path,
    runner: &dyn Runner,
    dist: &Path,
    work_dir: &Path,
) -> BuildResult<()> {
    for file in all_files(dist)? {
        if has_ext(&file, "dmg") {
            let p = file.to_string_lossy();
            execute(runner, root, &["hdiutil", "verify", &p])?;
        }
        if has_ext(&file, "pkg") {
            let expanded = work_dir.join("pkg-expanded");
            let (p, e) = (file.to_string_lossy(), expanded.to_string_lossy());
            execute(runner, root, &["pkgutil", "--expand", &p, &e])?;
        }
    }
    Ok(())
}

fn verify_macos_signature(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
) -> BuildResult<()> {
    let id = Channel::from_version(&opts.from_version).identity();
    let app = opts.work_dir.join(id.macos_app_name);
    let app_s = app.to_string_lossy();
    execute(
        runner,
        root,
        &["codesign", "--verify", "--deep", "--strict", &app_s],
    )?;
    execute(
        runner,
        root,
        &["spctl", "--assess", "--type", "exec", &app_s],
    )
}

fn has_ext(path: &Path, ext: &str) -> bool {
    path.extension().is_some_and(|e| e == ext)
}
