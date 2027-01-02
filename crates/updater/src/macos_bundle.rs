// SPDX-License-Identifier: GPL-2.0-only
//! macOS `.app` bundle staging and `.zip`/`.dmg`/`.tar.gz` extraction (`#4314`, `#4319`).

use crate::{
    error::UpdaterError,
    ports::{CommandExecutor, FileSystem},
};
use std::path::{Path, PathBuf};

/// Compute a sibling `.app` bundle path on the same volume as `active_app`.
pub(crate) fn macos_sibling_bundle(
    active_app: &Path,
    suffix: &str,
) -> Result<PathBuf, UpdaterError> {
    let parent = active_app.parent().ok_or_else(|| {
        UpdaterError::UpgradeFailed(format!(
            "{} has no parent volume directory",
            active_app.display()
        ))
    })?;
    let stem = active_app
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Oblikovati");
    Ok(parent.join(format!("{stem}.{suffix}.app")))
}

/// Extract a downloaded macOS archive (`.zip`, `.dmg`, or `.tar.gz`) into `staged_app`.
pub(crate) fn extract_macos_bundle(
    downloaded: &Path,
    install_kind: &str,
    staged_app: &Path,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
) -> Result<(), UpdaterError> {
    match effective_macos_kind(install_kind, downloaded) {
        "zip" => extract_macos_zip(downloaded, staged_app, fs, cmd),
        "dmg" => extract_macos_dmg(downloaded, staged_app, fs, cmd),
        "tar.gz" | "tgz" => extract_macos_tar(downloaded, staged_app, fs, cmd),
        "pkg" => Err(UpdaterError::UpgradeFailed(
            "flat macOS .pkg installer cannot be renamed onto .app; ship a .zip or .dmg bundle"
                .into(),
        )),
        _ => fs.rename(downloaded, staged_app),
    }
}

fn effective_macos_kind<'a>(install_kind: &'a str, downloaded: &Path) -> &'a str {
    if matches!(install_kind, "zip" | "dmg" | "tar.gz" | "tgz" | "pkg") {
        return install_kind;
    }
    let name = downloaded
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    if name.ends_with(".zip") {
        "zip"
    } else if name.ends_with(".dmg") {
        "dmg"
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        "tar.gz"
    } else if name.ends_with(".pkg") {
        "pkg"
    } else {
        install_kind
    }
}

fn extract_macos_zip(
    downloaded: &Path,
    staged_app: &Path,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
) -> Result<(), UpdaterError> {
    let unpack_dir = macos_sibling_unpack_dir(staged_app, "zip-unpack")?;
    fs.create_dir_all(&unpack_dir)?;
    let src = downloaded.to_string_lossy();
    let dst = unpack_dir.to_string_lossy();
    run_extract(cmd, "ditto", &["-x", "-k", &src, &dst])?;
    promote_unpacked_app(&unpack_dir, staged_app, fs)
}

fn extract_macos_tar(
    downloaded: &Path,
    staged_app: &Path,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
) -> Result<(), UpdaterError> {
    let unpack_dir = macos_sibling_unpack_dir(staged_app, "tar-unpack")?;
    fs.create_dir_all(&unpack_dir)?;
    let src = downloaded.to_string_lossy();
    let dst = unpack_dir.to_string_lossy();
    run_extract(cmd, "tar", &["-xzf", &src, "-C", &dst])?;
    promote_unpacked_app(&unpack_dir, staged_app, fs)
}

fn extract_macos_dmg(
    downloaded: &Path,
    staged_app: &Path,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
) -> Result<(), UpdaterError> {
    let mount_dir = macos_sibling_unpack_dir(staged_app, "dmg-mount")?;
    fs.create_dir_all(&mount_dir)?;
    let (src, mnt) = (downloaded.to_string_lossy(), mount_dir.to_string_lossy());
    attach_macos_dmg(cmd, &mnt, &src)?;
    let copy_res = copy_mounted_app(&mount_dir, staged_app, fs, cmd);
    let _ = cmd.run("hdiutil", &["detach", &mnt, "-force"]);
    let _ = fs.remove_path(&mount_dir);
    copy_res
}

fn attach_macos_dmg(cmd: &dyn CommandExecutor, mnt: &str, src: &str) -> Result<(), UpdaterError> {
    let attach = ["attach", "-nobrowse", "-readonly", "-mountpoint", mnt, src];
    run_extract(cmd, "hdiutil", &attach)
}

fn copy_mounted_app(
    mount_dir: &Path,
    staged_app: &Path,
    fs: &dyn FileSystem,
    cmd: &dyn CommandExecutor,
) -> Result<(), UpdaterError> {
    let app = find_unpacked_app(mount_dir, fs)?;
    let app_s = app.to_string_lossy();
    let dst_s = staged_app.to_string_lossy();
    run_extract(cmd, "ditto", &[&app_s, &dst_s])
}

fn promote_unpacked_app(
    unpack_dir: &Path,
    staged_app: &Path,
    fs: &dyn FileSystem,
) -> Result<(), UpdaterError> {
    let inner_app = find_unpacked_app(unpack_dir, fs)?;
    fs.rename(&inner_app, staged_app)?;
    let _ = fs.remove_path(unpack_dir);
    Ok(())
}

fn find_unpacked_app(dir: &Path, fs: &dyn FileSystem) -> Result<PathBuf, UpdaterError> {
    let entries = fs.list_dir(dir)?;
    entries
        .into_iter()
        .find(|p| p.extension().and_then(|e| e.to_str()) == Some("app"))
        .ok_or_else(|| {
            UpdaterError::UpgradeFailed(format!(
                "no .app bundle found inside extracted macOS archive {}",
                dir.display()
            ))
        })
}

fn macos_sibling_unpack_dir(staged_app: &Path, label: &str) -> Result<PathBuf, UpdaterError> {
    let parent = staged_app.parent().ok_or_else(|| {
        UpdaterError::UpgradeFailed(format!("{} has no parent directory", staged_app.display()))
    })?;
    Ok(parent.join(format!(".oblikovati-{label}")))
}

fn run_extract(cmd: &dyn CommandExecutor, prog: &str, args: &[&str]) -> Result<(), UpdaterError> {
    let out = cmd.run(prog, args)?;
    if out.status != 0 {
        return Err(UpdaterError::UpgradeFailed(format!(
            "{prog} extract exited {}: {}",
            out.status, out.stderr
        )));
    }
    Ok(())
}
