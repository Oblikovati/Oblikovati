// SPDX-License-Identifier: GPL-2.0-only
//! GPG-signed APT & DNF/YUM repositories and Arch Linux AUR (`PKGBUILD` / `.SRCINFO`) (`#4317`).

pub(crate) mod apt;
pub(crate) mod aur;
pub(crate) mod rpm;
#[cfg(test)]
mod tests;

use crate::{
    channel::Channel,
    process::{BuildResult, Runner},
};
use std::path::{Path, PathBuf};

/// Dispatch `cargo xtask release apt-repo <channel> --input <dir> --out <dir> --base-url <url> [--gpg-key <id>] [--keyring-pub <file>]`.
pub(crate) fn run_apt_cli(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    let opts = parse_repo_args("apt-repo", root, args)?;
    apt::generate_apt_repo(root, runner, &opts)
}

/// Dispatch `cargo xtask release rpm-repo <channel> --input <dir> --out <dir> --base-url <url> [--gpg-key <id>]`.
pub(crate) fn run_rpm_cli(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    let opts = parse_repo_args("rpm-repo", root, args)?;
    rpm::generate_rpm_repo(root, runner, &opts)
}

/// Dispatch `cargo xtask release aur <channel> --version <ver> --out <dir> --x86-url <url> --x86-sha256 <hex> --arm-url <url> --arm-sha256 <hex>`.
pub(crate) fn run_aur_cli(root: &Path, args: &[&str]) -> BuildResult<()> {
    let opts = aur::parse_aur_args(root, args)?;
    aur::write_aur_package(&opts)
}

/// Shared options for APT and DNF repository generation.
#[derive(Clone, Debug)]
pub(crate) struct RepoOptions {
    pub(crate) channel: Channel,
    pub(crate) input_dir: PathBuf,
    pub(crate) out_dir: PathBuf,
    pub(crate) base_url: String,
    pub(crate) gpg_key: Option<String>,
    pub(crate) keyring_pub: Option<PathBuf>,
    pub(crate) version: String,
}

#[derive(Default)]
struct RepoDraft {
    input_dir: Option<PathBuf>,
    out_dir: Option<PathBuf>,
    base_url: Option<String>,
    gpg_key: Option<String>,
    keyring_pub: Option<PathBuf>,
    version: Option<String>,
}

fn parse_repo_args(cmd: &str, root: &Path, args: &[&str]) -> BuildResult<RepoOptions> {
    let [ch, rest @ ..] = args else {
        return Err(format!(
            "{cmd}: expected <stable|nightly> --input <dir> --out <dir> --base-url <url>"
        ));
    };
    let channel = Channel::parse(ch)?;
    let draft = collect_repo_flags(cmd, root, rest)?;
    finalize_repo_options(cmd, channel, draft)
}

fn collect_repo_flags(cmd: &str, root: &Path, rest: &[&str]) -> BuildResult<RepoDraft> {
    let (mut draft, mut idx) = (RepoDraft::default(), 0);
    while idx < rest.len() {
        let val = rest
            .get(idx + 1)
            .ok_or_else(|| format!("{cmd}: missing flag value"))?;
        apply_repo_flag(cmd, root, rest[idx], val, &mut draft)?;
        idx += 2;
    }
    Ok(draft)
}

fn apply_repo_flag(
    cmd: &str,
    root: &Path,
    flag: &str,
    val: &str,
    draft: &mut RepoDraft,
) -> BuildResult<()> {
    match flag {
        "--input" => draft.input_dir = Some(resolve(root, val)),
        "--out" => draft.out_dir = Some(resolve(root, val)),
        "--base-url" => draft.base_url = Some(val.to_owned()),
        "--gpg-key" => draft.gpg_key = Some(val.to_owned()),
        "--keyring-pub" => draft.keyring_pub = Some(resolve(root, val)),
        "--version" => draft.version = Some(val.to_owned()),
        other => return Err(format!("{cmd} {other:?}: unexpected flag")),
    }
    Ok(())
}

fn finalize_repo_options(
    cmd: &str,
    channel: Channel,
    draft: RepoDraft,
) -> BuildResult<RepoOptions> {
    Ok(RepoOptions {
        channel,
        input_dir: draft
            .input_dir
            .ok_or_else(|| format!("{cmd}: missing --input"))?,
        out_dir: draft
            .out_dir
            .ok_or_else(|| format!("{cmd}: missing --out"))?,
        base_url: draft
            .base_url
            .unwrap_or_else(|| "https://packages.oblikovati.org".into()),
        gpg_key: draft.gpg_key,
        keyring_pub: draft.keyring_pub,
        version: draft.version.unwrap_or_else(|| "1.0.0".into()),
    })
}

pub(crate) fn resolve(root: &Path, raw: &str) -> PathBuf {
    let p = Path::new(raw);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        root.join(p)
    }
}
