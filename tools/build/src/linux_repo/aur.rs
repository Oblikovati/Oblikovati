// SPDX-License-Identifier: GPL-2.0-only
//! Deterministic Arch Linux `AUR` (`PKGBUILD` and `.SRCINFO`) generator (`#4317`).

use super::resolve;
use crate::{
    channel::Channel, platform::validate_version, process::BuildResult, release_config::hex_digest,
    tree::write_text,
};
use std::path::{Path, PathBuf};

/// Inputs for generating deterministic `PKGBUILD` and `.SRCINFO` files.
#[derive(Clone, Debug)]
pub(crate) struct AurOptions {
    pub(crate) channel: Channel,
    pub(crate) version: String,
    pub(crate) out_dir: PathBuf,
    pub(crate) x86_64_url: String,
    pub(crate) x86_64_sha256: String,
    pub(crate) aarch64_url: String,
    pub(crate) aarch64_sha256: String,
}

#[derive(Default)]
struct AurDraft {
    version: Option<String>,
    out_dir: Option<PathBuf>,
    x86_url: Option<String>,
    x86_sha: Option<String>,
    arm_url: Option<String>,
    arm_sha: Option<String>,
}

/// Parse CLI flags for `cargo xtask release aur`.
pub(crate) fn parse_aur_args(root: &Path, args: &[&str]) -> BuildResult<AurOptions> {
    let [ch, rest @ ..] = args else {
        return Err("aur: expected <stable|nightly> --version <ver> --out <dir> ...".into());
    };
    let channel = Channel::parse(ch)?;
    let (mut draft, mut idx) = (AurDraft::default(), 0);
    while idx < rest.len() {
        let val = rest.get(idx + 1).ok_or("aur: missing flag value")?;
        match rest[idx] {
            "--version" => draft.version = Some((*val).to_owned()),
            "--out" => draft.out_dir = Some(resolve(root, val)),
            "--x86-url" => draft.x86_url = Some((*val).to_owned()),
            "--x86-sha256" => draft.x86_sha = Some((*val).to_owned()),
            "--arm-url" => draft.arm_url = Some((*val).to_owned()),
            "--arm-sha256" => draft.arm_sha = Some((*val).to_owned()),
            flag => return Err(format!("aur {flag:?}: unexpected flag")),
        }
        idx += 2;
    }
    finalize_aur(channel, draft)
}

fn finalize_aur(channel: Channel, draft: AurDraft) -> BuildResult<AurOptions> {
    let version = draft.version.ok_or("aur: missing --version")?;
    validate_version(&version)?;
    let x86_64_sha256 = draft.x86_sha.ok_or("aur: missing --x86-sha256")?;
    let aarch64_sha256 = draft.arm_sha.ok_or("aur: missing --arm-sha256")?;
    if !hex_digest(&x86_64_sha256, 64) || !hex_digest(&aarch64_sha256, 64) {
        return Err("aur sha256: expected 64-char lowercase hex SHA-256".into());
    }
    Ok(AurOptions {
        channel,
        version,
        out_dir: draft.out_dir.ok_or("aur: missing --out")?,
        x86_64_url: draft.x86_url.ok_or("aur: missing --x86-url")?,
        x86_64_sha256,
        aarch64_url: draft.arm_url.ok_or("aur: missing --arm-url")?,
        aarch64_sha256,
    })
}

/// Write `PKGBUILD` and `.SRCINFO` into `opts.out_dir`.
pub(crate) fn write_aur_package(opts: &AurOptions) -> BuildResult<()> {
    write_text(&opts.out_dir.join("PKGBUILD"), &render_pkgbuild(opts))?;
    write_text(&opts.out_dir.join(".SRCINFO"), &render_srcinfo(opts))
}

/// Render a deterministic Arch Linux `PKGBUILD` for `oblikovati-bin` or `oblikovati-nightly-bin`.
pub(crate) fn render_pkgbuild(opts: &AurOptions) -> String {
    let id = opts.channel.identity();
    let pkgver = opts.version.replace('-', "_");
    format!(
        "# Maintainer: Oblikovati Project <maintainers@oblikovati.org>\n\
         pkgname={aur}\n\
         pkgver={pkgver}\n\
         pkgrel=1\n\
         pkgdesc=\"Parametric, feature-based mechanical CAD application ({ch} channel)\"\n\
         arch=('x86_64' 'aarch64')\n\
         url=\"https://github.com/Oblikovati/Oblikovati\"\n\
         license=('GPL-2.0-only')\n\
         depends=('glibc' 'gcc-libs' 'vulkan-icd-loader' 'libx11' 'wayland' 'shared-mime-info' 'hicolor-icon-theme' 'desktop-file-utils')\n\
         provides=('{pkg}')\n\
         options=('!strip')\n\
         source_x86_64=(\"{x86_url}\")\n\
         source_aarch64=(\"{arm_url}\")\n\
         sha256sums_x86_64=('{x86_sha}')\n\
         sha256sums_aarch64=('{arm_sha}')\n\n\
         package() {{\n\
           bsdtar -xf \"${{srcdir}}/\"*.deb -C \"${{srcdir}}\"\n\
           bsdtar -xf \"${{srcdir}}/data.tar.\"* -C \"${{pkgdir}}\"\n\
         }}\n",
        aur = id.aur_package,
        ch = opts.channel.as_str(),
        pkg = id.package_name,
        x86_url = opts.x86_64_url,
        arm_url = opts.aarch64_url,
        x86_sha = opts.x86_64_sha256,
        arm_sha = opts.aarch64_sha256,
    )
}

/// Render matching `.SRCINFO` metadata in exact parity with `render_pkgbuild`.
pub(crate) fn render_srcinfo(opts: &AurOptions) -> String {
    let id = opts.channel.identity();
    let pkgver = opts.version.replace('-', "_");
    format!(
        "pkgbase = {aur}\n\
         \tpkgdesc = Parametric, feature-based mechanical CAD application ({ch} channel)\n\
         \tpkgver = {pkgver}\n\
         \tpkgrel = 1\n\
         \turl = https://github.com/Oblikovati/Oblikovati\n\
         \tarch = x86_64\n\
         \tarch = aarch64\n\
         \tlicense = GPL-2.0-only\n\
         \tdepends = glibc\n\
         \tdepends = gcc-libs\n\
         \tdepends = vulkan-icd-loader\n\
         \tdepends = libx11\n\
         \tdepends = wayland\n\
         \tdepends = shared-mime-info\n\
         \tdepends = hicolor-icon-theme\n\
         \tdepends = desktop-file-utils\n\
         \tprovides = {pkg}\n\
         \toptions = !strip\n\
         \tsource_x86_64 = {x86_url}\n\
         \tsha256sums_x86_64 = {x86_sha}\n\
         \tsource_aarch64 = {arm_url}\n\
         \tsha256sums_aarch64 = {arm_sha}\n\n\
         pkgname = {aur}\n",
        aur = id.aur_package,
        ch = opts.channel.as_str(),
        pkg = id.package_name,
        x86_url = opts.x86_64_url,
        x86_sha = opts.x86_64_sha256,
        arm_url = opts.aarch64_url,
        arm_sha = opts.aarch64_sha256,
    )
}
