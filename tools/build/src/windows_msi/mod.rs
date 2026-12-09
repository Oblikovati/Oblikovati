// SPDX-License-Identifier: GPL-2.0-only
//! Windows WiX `.msi` builder and `winget` manifest pipeline (`#4318`, `ADR-0049`).

#[cfg(test)]
mod tests;
pub(crate) mod winget;
pub(crate) mod wxs;

use crate::{
    channel::Channel,
    distribution::sha256,
    platform::Platform,
    process::{BuildResult, Runner, execute},
    tree::write_text,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Build `oblikovati-<version>-windows-<arch>.msi` via `wix build` and optionally Authenticode-sign it.
pub(crate) fn build_msi(
    root: &Path,
    runner: &dyn Runner,
    platform: Platform,
    stage: &Path,
    resources: &Path,
    version: &str,
    signed: bool,
) -> BuildResult<PathBuf> {
    let pkg = Channel::from_version(version).identity().package_name;
    let wxs_path = write_wxs_manifest(root, platform, stage, resources, version, pkg)?;
    let out_msi = prepare_msi_output(root, platform, version, pkg)?;
    run_wix_build(root, runner, platform.target, &wxs_path, &out_msi)?;
    if signed && let Some(creds) = crate::signing::optional_windows_credentials()? {
        crate::signing::sign_windows_file(root, runner, &out_msi, &creds)?;
    }
    sha256(&out_msi)?;
    Ok(out_msi)
}

fn write_wxs_manifest(
    root: &Path,
    platform: Platform,
    stage: &Path,
    resources: &Path,
    version: &str,
    pkg: &str,
) -> BuildResult<PathBuf> {
    let wxs_dir = root.join("target/windows-msi").join(platform.suffix);
    fs::create_dir_all(&wxs_dir).map_err(|e| format!("{}: {e}", wxs_dir.display()))?;
    let wxs_path = wxs_dir.join(format!("{pkg}.wxs"));
    let body = wxs::render_wxs(platform.target, version, stage, resources)?;
    write_text(&wxs_path, &body)?;
    Ok(wxs_path)
}

fn prepare_msi_output(
    root: &Path,
    platform: Platform,
    version: &str,
    pkg: &str,
) -> BuildResult<PathBuf> {
    let dist = root.join("dist");
    fs::create_dir_all(&dist).map_err(|e| format!("{}: {e}", dist.display()))?;
    Ok(dist.join(format!("{pkg}-{version}-{}.msi", platform.suffix)))
}

fn run_wix_build(
    root: &Path,
    runner: &dyn Runner,
    target: &str,
    wxs_path: &Path,
    out_msi: &Path,
) -> BuildResult<()> {
    let arch = if target.starts_with("aarch64") {
        "arm64"
    } else {
        "x64"
    };
    let out_str = out_msi.to_string_lossy();
    let wxs_str = wxs_path.to_string_lossy();
    execute(
        runner,
        root,
        &["wix", "build", "-arch", arch, "-o", &out_str, &wxs_str],
    )
}
