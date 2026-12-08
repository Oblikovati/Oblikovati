// SPDX-License-Identifier: GPL-2.0-only
//! Release packaging, macOS universal staging, and local rehearsal.

use super::preflight::run_preflight;
use crate::{
    distribution::sha256,
    driver,
    process::{BuildResult, Runner},
    release_config,
    tree::all_files,
    version, wasm,
};
use flate2::read::GzDecoder;
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};
use tar::Archive;

/// Parse CLI args and run `cargo xtask release package <target> <version> [--signed]`.
pub(crate) fn run_package_cli(
    root: &Path,
    runner: &dyn Runner,
    target: &str,
    version: &str,
    rest: &[&str],
) -> BuildResult<()> {
    let signed = match rest {
        [] => false,
        ["--signed"] => true,
        _ => {
            return Err(format!(
                "release package {rest:?}: expected optional --signed"
            ));
        }
    };
    driver::package(root, runner, target, version, signed)
}

/// Parse CLI args and run `cargo xtask release mac-bundle <version> [--signed] [--stage-archives <dir>]`.
pub(crate) fn run_mac_bundle_cli(
    root: &Path,
    runner: &dyn Runner,
    version: &str,
    rest: &[&str],
) -> BuildResult<()> {
    let (signed, archives) = parse_mac_bundle_args(rest)?;
    if let Some(dir) = archives {
        unpack_macos_stages(root, &dir)?;
    }
    driver::mac_bundle(root, runner, version, signed)
}

fn parse_mac_bundle_args(rest: &[&str]) -> BuildResult<(bool, Option<PathBuf>)> {
    let (mut signed, mut archives, mut idx) = (false, None, 0);
    while idx < rest.len() {
        idx = consume_mac_bundle_arg(rest, idx, &mut signed, &mut archives)?;
    }
    Ok((signed, archives))
}

fn consume_mac_bundle_arg(
    rest: &[&str],
    idx: usize,
    signed: &mut bool,
    archives: &mut Option<PathBuf>,
) -> BuildResult<usize> {
    if rest[idx] == "--signed" {
        *signed = true;
        return Ok(idx + 1);
    }
    if rest[idx] != "--stage-archives" {
        return Err(format!("mac-bundle {:?}: unexpected flag", rest[idx]));
    }
    let dir = rest.get(idx + 1).ok_or("--stage-archives: expected dir")?;
    *archives = Some(PathBuf::from(dir));
    Ok(idx + 2)
}

/// Extract downloaded `macos-stage-macos-{amd64,arm64}.tar.gz` archives into `stage/`.
pub(crate) fn unpack_macos_stages(root: &Path, archives_dir: &Path) -> BuildResult<()> {
    for suffix in ["macos-amd64", "macos-arm64"] {
        let archive = archives_dir.join(format!("macos-stage-{suffix}.tar.gz"));
        let dest = root.join("stage").join(suffix);
        extract_tar_gz(&archive, &dest)?;
    }
    Ok(())
}

fn extract_tar_gz(archive_path: &Path, dest: &Path) -> BuildResult<()> {
    if dest.exists() {
        fs::remove_dir_all(dest).map_err(|err| format!("clear {}: {err}", dest.display()))?;
    }
    fs::create_dir_all(dest).map_err(|err| format!("create {}: {err}", dest.display()))?;
    let file = File::open(archive_path)
        .map_err(|err| format!("open {}: {err}", archive_path.display()))?;
    Archive::new(GzDecoder::new(file))
        .unpack(dest)
        .map_err(|err| {
            format!(
                "unpack {} to {}: {err}",
                archive_path.display(),
                dest.display()
            )
        })
}

/// Parse CLI args and run local end-to-end `cargo xtask release rehearse [--version <ver>]`.
pub(crate) fn run_rehearse_cli(root: &Path, runner: &dyn Runner, rest: &[&str]) -> BuildResult<()> {
    let version_override = match rest {
        [] => None,
        ["--version", ver] => Some(*ver),
        _ => {
            return Err(format!(
                "release rehearse {rest:?}: expected optional --version <ver>"
            ));
        }
    };
    run_rehearse(root, runner, version_override)
}

/// Local end-to-end release rehearsal: preflight build + host package + wasm-package + SHA-256 verification.
pub(crate) fn run_rehearse(
    root: &Path,
    runner: &dyn Runner,
    version_override: Option<&str>,
) -> BuildResult<()> {
    let config = release_config::load(root)?;
    let target = resolve_host_target(root, runner)?;
    let version = resolve_rehearsal_version(root, runner, &config, version_override)?;
    run_preflight(root, runner, "build", None)?;
    driver::package(root, runner, &target, &version, false)?;
    wasm::package(root, runner, &version)?;
    verify_dist_archives(&root.join("dist"))
}

fn resolve_host_target(root: &Path, runner: &dyn Runner) -> BuildResult<String> {
    let info = runner.output(root, "rustc", &["-vV"])?;
    info.lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_owned))
        .ok_or_else(|| format!("rustc -vV: expected a `host:` line in {info:?}"))
}

fn resolve_rehearsal_version(
    root: &Path,
    runner: &dyn Runner,
    config: &release_config::ReleaseConfig,
    explicit: Option<&str>,
) -> BuildResult<String> {
    if let Some(ver) = explicit {
        return Ok(ver.to_owned());
    }
    version::compute(
        root,
        runner,
        config.product.major,
        &config.api.version,
        "nightly",
        chrono::Utc::now(),
    )
}

fn verify_dist_archives(dist: &Path) -> BuildResult<()> {
    let files = all_files(dist)?;
    if files.is_empty() {
        return Err(format!(
            "release rehearse: expected generated archives in {}",
            dist.display()
        ));
    }
    for file in files {
        let digest = sha256(&file)?;
        println!("SHA-256 {}  {}", digest, file.display());
    }
    Ok(())
}
