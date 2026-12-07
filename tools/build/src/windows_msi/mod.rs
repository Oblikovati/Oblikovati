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
    let wxs_dir = root.join("target/windows-msi").join(platform.suffix);
    fs::create_dir_all(&wxs_dir).map_err(|e| format!("{}: {e}", wxs_dir.display()))?;
    let wxs_path = wxs_dir.join(format!("{pkg}.wxs"));
    write_text(
        &wxs_path,
        &wxs::render_wxs(platform.target, version, stage, resources)?,
    )?;
    let dist = root.join("dist");
    fs::create_dir_all(&dist).map_err(|e| format!("{}: {e}", dist.display()))?;
    let out_msi = dist.join(format!("{pkg}-{version}-{}.msi", platform.suffix));
    let arch = if platform.target.starts_with("aarch64") {
        "arm64"
    } else {
        "x64"
    };
    execute(
        runner,
        root,
        &[
            "wix",
            "build",
            "-arch",
            arch,
            "-o",
            &out_msi.to_string_lossy(),
            &wxs_path.to_string_lossy(),
        ],
    )?;
    if signed {
        let creds = crate::signing::windows_credentials()?;
        crate::signing::sign_windows_file(root, runner, &out_msi, &creds)?;
    }
    sha256(&out_msi)?;
    Ok(out_msi)
}
