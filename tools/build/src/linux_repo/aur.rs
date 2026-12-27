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
    let mut draft = AurDraft::default();
    for pair in rest.chunks(2) {
        apply_aur_flag(root, pair, &mut draft)?;
    }
    finalize_aur(channel, draft)
}

fn apply_aur_flag(root: &Path, pair: &[&str], draft: &mut AurDraft) -> BuildResult<()> {
    let [flag, val] = pair else {
        return Err("aur: missing flag value".into());
    };
    match *flag {
        "--version" => draft.version = Some((*val).to_owned()),
        "--out" => draft.out_dir = Some(resolve(root, val)),
        "--x86-url" => draft.x86_url = Some((*val).to_owned()),
        "--x86-sha256" => draft.x86_sha = Some((*val).to_owned()),
        "--arm-url" => draft.arm_url = Some((*val).to_owned()),
        "--arm-sha256" => draft.arm_sha = Some((*val).to_owned()),
        _ => return Err(format!("aur {flag:?}: unexpected flag")),
    }
    Ok(())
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

const PKGBUILD_TEMPLATE: &str = "\
# Maintainer: Oblikovati Project <maintainers@oblikovati.org>
pkgname={aur}
pkgver={pkgver}
pkgrel=1
pkgdesc=\"Parametric, feature-based mechanical CAD application ({ch} channel)\"
arch=('x86_64' 'aarch64')
url=\"https://github.com/Oblikovati/Oblikovati\"
license=('GPL-2.0-only')
depends=('glibc' 'gcc-libs' 'vulkan-icd-loader' 'libx11' 'wayland' 'shared-mime-info' 'hicolor-icon-theme' 'desktop-file-utils')
provides=('{pkg}')
options=('!strip')
source_x86_64=(\"{x86_url}\")
source_aarch64=(\"{arm_url}\")
sha256sums_x86_64=('{x86_sha}')
sha256sums_aarch64=('{arm_sha}')

package() {
  bsdtar -xf \"${srcdir}/\"*.deb -C \"${srcdir}\"
  bsdtar -xf \"${srcdir}/data.tar.\"* -C \"${pkgdir}\"
}
";

const SRCINFO_TEMPLATE: &str = "\
pkgbase = {aur}
\tpkgdesc = Parametric, feature-based mechanical CAD application ({ch} channel)
\tpkgver = {pkgver}
\tpkgrel = 1
\turl = https://github.com/Oblikovati/Oblikovati
\tarch = x86_64
\tarch = aarch64
\tlicense = GPL-2.0-only
\tdepends = glibc
\tdepends = gcc-libs
\tdepends = vulkan-icd-loader
\tdepends = libx11
\tdepends = wayland
\tdepends = shared-mime-info
\tdepends = hicolor-icon-theme
\tdepends = desktop-file-utils
\tprovides = {pkg}
\toptions = !strip
\tsource_x86_64 = {x86_url}
\tsha256sums_x86_64 = {x86_sha}
\tsource_aarch64 = {arm_url}
\tsha256sums_aarch64 = {arm_sha}

pkgname = {aur}
";

/// Render a deterministic Arch Linux `PKGBUILD` for `oblikovati-bin` or `oblikovati-nightly-bin`.
pub(crate) fn render_pkgbuild(opts: &AurOptions) -> String {
    apply_aur_template(PKGBUILD_TEMPLATE, opts)
}

/// Render matching `.SRCINFO` metadata in exact parity with `render_pkgbuild`.
pub(crate) fn render_srcinfo(opts: &AurOptions) -> String {
    apply_aur_template(SRCINFO_TEMPLATE, opts)
}

fn apply_aur_template(template: &str, opts: &AurOptions) -> String {
    let id = opts.channel.identity();
    let pkgver = opts.version.replace('-', "_");
    template
        .replace("{aur}", id.aur_package)
        .replace("{pkgver}", &pkgver)
        .replace("{ch}", opts.channel.as_str())
        .replace("{pkg}", id.package_name)
        .replace("{x86_url}", &opts.x86_64_url)
        .replace("{arm_url}", &opts.aarch64_url)
        .replace("{x86_sha}", &opts.x86_64_sha256)
        .replace("{arm_sha}", &opts.aarch64_sha256)
}
