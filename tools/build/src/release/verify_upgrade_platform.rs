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
        let has_thumb = contents.contains(THUMBNAILER_BINARY)
            || contents.contains("oblikovati-nightly-thumbnailer");
        if !contents.is_empty() && !has_thumb {
            return Err(format!(
                "verify-upgrade {}: missing thumbnailer binary in .deb contents",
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
    let plan = container_check_plan(dist, files);
    for (image, script) in &plan {
        run_container_cmd(root, runner, runtime, dist, image, script)?;
    }
    Ok(!plan.is_empty())
}

fn container_check_plan(dist: &Path, files: &[PathBuf]) -> Vec<(&'static str, String)> {
    let mut plan = Vec::new();
    let (deb_suf, rpm_suf) = host_linux_pkg_suffixes();
    if let Some(rel) = select_rel_linux_pkg(dist, files, "deb", deb_suf) {
        plan.push((
            "ubuntu:24.04",
            format!("apt-get update && apt-get install -y \"/dist/{rel}\""),
        ));
    }
    if let Some(rel) = select_rel_linux_pkg(dist, files, "rpm", rpm_suf) {
        plan.push(("fedora:41", format!("dnf install -y \"/dist/{rel}\"")));
    }
    if let Some(aur_dir) = find_rel_pkgbuild_dir(dist, files) {
        plan.push((
            "archlinux:latest",
            format!("cd \"/dist/{aur_dir}\" && makepkg --printsrcinfo >/dev/null"),
        ));
    }
    plan
}

fn host_linux_pkg_suffixes() -> (&'static str, &'static str) {
    if std::env::consts::ARCH == "aarch64" {
        ("_arm64.deb", ".aarch64.rpm")
    } else {
        ("_amd64.deb", ".x86_64.rpm")
    }
}

fn select_rel_linux_pkg(
    dist: &Path,
    files: &[PathBuf],
    ext: &str,
    arch_suffix: &str,
) -> Option<String> {
    let pkgs: Vec<&PathBuf> = files.iter().filter(|f| has_ext(f, ext)).collect();
    let chosen = pkgs
        .iter()
        .copied()
        .find(|p| p.to_string_lossy().ends_with(arch_suffix))
        .or_else(|| (pkgs.len() == 1).then(|| pkgs[0]))?;
    rel_slash_path(dist, chosen)
}

fn find_rel_pkgbuild_dir(dist: &Path, files: &[PathBuf]) -> Option<String> {
    let pkgbuild = files
        .iter()
        .find(|f| f.file_name().is_some_and(|n| n == "PKGBUILD"))?;
    let parent = pkgbuild.parent()?;
    if parent == dist {
        return Some(".".into());
    }
    rel_slash_path(dist, parent)
}

fn rel_slash_path(base: &Path, target: &Path) -> Option<String> {
    let rel = target.strip_prefix(base).ok()?;
    Some(rel.to_string_lossy().replace('\\', "/"))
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
    if let Some(dist) = &opts.dist_dir {
        verify_windows_dist_thumbnailer(dist)?;
    }
    let (msi_from, msi_to) = resolve_windows_msis(opts)?;
    let (from_s, to_s) = (msi_from.to_string_lossy(), msi_to.to_string_lossy());
    for msi in [&from_s, &to_s] {
        execute(
            runner,
            root,
            &["msiexec", "/i", msi, "/qn", "MSIINSTALLPERUSER=1"],
        )?;
    }
    execute(runner, root, &["msiexec", "/x", &to_s, "/qn"])
}

fn verify_windows_dist_thumbnailer(dist: &Path) -> BuildResult<()> {
    let files = all_files(dist)?;
    let has_dll = files.iter().any(|f| {
        f.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("oblikovati_thumbnailer.dll"))
    });
    let has_pkg = files.iter().any(|f| has_ext(f, "msi") || has_ext(f, "zip"));
    if !has_dll && !has_pkg {
        return Err(format!(
            "verify-upgrade --dist {}: expected Windows MSI/zip or oblikovati_thumbnailer.dll",
            dist.display()
        ));
    }
    Ok(())
}

fn resolve_windows_msis(opts: &VerifyUpgradeOptions) -> BuildResult<(PathBuf, PathBuf)> {
    let suffix = host_windows_msi_suffix();
    if let Some(found) = find_dist_msi(opts.dist_dir.as_deref(), suffix)? {
        return Ok((found.clone(), found));
    }
    let pkg = Channel::from_version(&opts.from_version)
        .identity()
        .package_name;
    let from = opts
        .work_dir
        .join(format!("{pkg}-{}-{suffix}", opts.from_version));
    let to = opts
        .work_dir
        .join(format!("{pkg}-{}-{suffix}", opts.to_version));
    Ok((from, to))
}

fn find_dist_msi(dist: Option<&Path>, suffix: &str) -> BuildResult<Option<PathBuf>> {
    let Some(dist) = dist else {
        return Ok(None);
    };
    let msis: Vec<PathBuf> = all_files(dist)?
        .into_iter()
        .filter(|f| has_ext(f, "msi"))
        .collect();
    Ok(select_host_msi(&msis, suffix))
}

fn host_windows_msi_suffix() -> &'static str {
    if std::env::consts::ARCH == "aarch64" {
        "windows-arm64.msi"
    } else {
        "windows-amd64.msi"
    }
}

fn select_host_msi(msis: &[PathBuf], arch_suffix: &str) -> Option<PathBuf> {
    msis.iter()
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(arch_suffix))
        })
        .or_else(|| (msis.len() == 1).then(|| &msis[0]))
        .cloned()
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
            verify_macos_pkg_extension(root, runner, &file, work_dir)?;
        }
    }
    Ok(())
}

fn verify_macos_pkg_extension(
    root: &Path,
    runner: &dyn Runner,
    pkg: &Path,
    work_dir: &Path,
) -> BuildResult<()> {
    let expanded = work_dir.join("pkg-expanded");
    let (p, e) = (pkg.to_string_lossy(), expanded.to_string_lossy());
    execute(runner, root, &["pkgutil", "--expand", &p, &e])?;
    let payload_list = runner
        .output(root, "pkgutil", &["--payload-files", &p])
        .unwrap_or_default();
    if !payload_list.is_empty() && !payload_list.contains("OblikovatiThumbnailExtension.appex") {
        return Err(format!(
            "verify-upgrade {}: missing OblikovatiThumbnailExtension.appex in .pkg payload",
            pkg.display()
        ));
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
    unpack_macos_dist_zip_if_present(root, runner, opts, &app)?;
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

fn unpack_macos_dist_zip_if_present(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
    app: &Path,
) -> BuildResult<()> {
    let (Some(dist), false) = (&opts.dist_dir, app.exists()) else {
        return Ok(());
    };
    let Some(zip) = all_files(dist)?
        .into_iter()
        .find(|p| p.to_string_lossy().ends_with("macos-universal.zip"))
    else {
        return Ok(());
    };
    let (z, w) = (zip.to_string_lossy(), opts.work_dir.to_string_lossy());
    execute(runner, root, &["ditto", "-x", "-k", &z, &w])
}

fn has_ext(path: &Path, ext: &str) -> bool {
    path.extension().is_some_and(|e| e == ext)
}
