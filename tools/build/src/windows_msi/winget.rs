// SPDX-License-Identifier: GPL-2.0-only
//! Multi-arch `winget` YAML manifest generator (`cargo xtask release winget`, #4318).

use crate::{
    channel::Channel, platform::validate_version, process::BuildResult, release_config::hex_digest,
    tree::write_text,
};
use std::path::{Path, PathBuf};

/// Inputs for `cargo xtask release winget`.
#[derive(Clone, Debug)]
pub(crate) struct WingetOptions {
    pub(crate) channel: Channel,
    pub(crate) version: String,
    pub(crate) out_dir: PathBuf,
    pub(crate) x64_url: String,
    pub(crate) x64_sha256: String,
    pub(crate) arm64_url: String,
    pub(crate) arm64_sha256: String,
}

#[derive(Default)]
struct WingetDraft {
    version: Option<String>,
    out_dir: Option<PathBuf>,
    x64_url: Option<String>,
    x64_sha: Option<String>,
    arm64_url: Option<String>,
    arm64_sha: Option<String>,
}

/// Dispatch `cargo xtask release winget <channel> --version <ver> --out <dir> ...`.
pub(crate) fn run_winget_cli(root: &Path, args: &[&str]) -> BuildResult<()> {
    let opts = parse_winget_args(root, args)?;
    write_winget_manifests(&opts)
}

fn parse_winget_args(root: &Path, args: &[&str]) -> BuildResult<WingetOptions> {
    let [ch, rest @ ..] = args else {
        return Err("winget: expected <stable|nightly> --version <ver> --out <dir> ...".into());
    };
    let channel = Channel::parse(ch)?;
    let mut draft = WingetDraft::default();
    for pair in rest.chunks(2) {
        apply_winget_flag(root, pair, &mut draft)?;
    }
    finalize_winget(channel, draft)
}

fn apply_winget_flag(root: &Path, pair: &[&str], draft: &mut WingetDraft) -> BuildResult<()> {
    let [flag, val] = pair else {
        return Err("winget: missing flag value".into());
    };
    match *flag {
        "--version" => draft.version = Some((*val).to_owned()),
        "--out" => draft.out_dir = Some(resolve(root, val)),
        "--x64-url" => draft.x64_url = Some((*val).to_owned()),
        "--x64-sha256" => draft.x64_sha = Some((*val).to_owned()),
        "--arm64-url" => draft.arm64_url = Some((*val).to_owned()),
        "--arm64-sha256" => draft.arm64_sha = Some((*val).to_owned()),
        _ => return Err(format!("winget {flag:?}: unexpected flag")),
    }
    Ok(())
}

fn finalize_winget(channel: Channel, draft: WingetDraft) -> BuildResult<WingetOptions> {
    let version = draft.version.ok_or("winget: missing --version")?;
    validate_version(&version)?;
    let x64_sha256 = draft.x64_sha.ok_or("winget: missing --x64-sha256")?;
    let arm64_sha256 = draft.arm64_sha.ok_or("winget: missing --arm64-sha256")?;
    if !hex_digest(&x64_sha256, 64) || !hex_digest(&arm64_sha256, 64) {
        return Err("winget sha256: expected 64-char lowercase hex SHA-256".into());
    }
    Ok(WingetOptions {
        channel,
        version,
        out_dir: draft.out_dir.ok_or("winget: missing --out")?,
        x64_url: draft.x64_url.ok_or("winget: missing --x64-url")?,
        x64_sha256,
        arm64_url: draft.arm64_url.ok_or("winget: missing --arm64-url")?,
        arm64_sha256,
    })
}

/// Emit version, installer, and default-locale `winget` YAML manifests.
pub(crate) fn write_winget_manifests(opts: &WingetOptions) -> BuildResult<()> {
    let pkg_id = winget_package_id(opts.channel);
    write_text(
        &opts.out_dir.join(format!("{pkg_id}.yaml")),
        &render_version_yaml(pkg_id, &opts.version),
    )?;
    write_text(
        &opts.out_dir.join(format!("{pkg_id}.installer.yaml")),
        &render_installer_yaml(pkg_id, opts),
    )?;
    write_text(
        &opts.out_dir.join(format!("{pkg_id}.locale.en-US.yaml")),
        &render_locale_yaml(pkg_id, opts),
    )
}

fn render_version_yaml(pkg_id: &str, version: &str) -> String {
    format!(
        "PackageIdentifier: {pkg_id}\n\
         PackageVersion: {version}\n\
         DefaultLocale: en-US\n\
         ManifestType: version\n\
         ManifestVersion: 1.6.0\n"
    )
}

fn render_locale_yaml(pkg_id: &str, opts: &WingetOptions) -> String {
    format!(
        "PackageIdentifier: {pkg_id}\n\
         PackageVersion: {}\n\
         PackageLocale: en-US\n\
         Publisher: Oblikovati Project\n\
         PackageName: {}\n\
         License: GPL-2.0-only\n\
         ShortDescription: Parametric, feature-based mechanical CAD application\n\
         ManifestType: defaultLocale\n\
         ManifestVersion: 1.6.0\n",
        opts.version,
        opts.channel.identity().display_name
    )
}

const WINGET_INSTALLER_HEADER: &str = "\
InstallerType: wix
Scope: user
UpgradeBehavior: install";

fn render_installer_yaml(pkg_id: &str, opts: &WingetOptions) -> String {
    let upgrade_code = opts.channel.identity().windows_upgrade_code;
    let x64_sha = opts.x64_sha256.to_ascii_uppercase();
    let arm64_sha = opts.arm64_sha256.to_ascii_uppercase();
    let ver = &opts.version;
    let (x64_url, arm64_url) = (&opts.x64_url, &opts.arm64_url);
    format!(
        "PackageIdentifier: {pkg_id}\nPackageVersion: {ver}\n{WINGET_INSTALLER_HEADER}\n\
         ProductCode: '{upgrade_code}'\nInstallers:\n\
         - Architecture: x64\n  InstallerUrl: {x64_url}\n  InstallerSha256: {x64_sha}\n\
         - Architecture: arm64\n  InstallerUrl: {arm64_url}\n  InstallerSha256: {arm64_sha}\n\
         ManifestType: installer\nManifestVersion: 1.6.0\n"
    )
}

fn winget_package_id(channel: Channel) -> &'static str {
    match channel {
        Channel::Stable => "Oblikovati.Oblikovati",
        Channel::Nightly => "Oblikovati.Oblikovati.Preview",
    }
}

fn resolve(root: &Path, raw: &str) -> PathBuf {
    let p = Path::new(raw);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        root.join(p)
    }
}
