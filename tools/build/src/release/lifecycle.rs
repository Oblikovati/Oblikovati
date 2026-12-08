// SPDX-License-Identifier: GPL-2.0-only
//! Release packaging, macOS universal staging, local rehearsal, and draft-to-immutable publication.

use super::preflight::run_preflight;
use crate::{
    distribution::sha256,
    driver,
    process::{BuildResult, Runner, execute},
    release_config::{self, hex_digest},
    tree::all_files,
    version, wasm,
};
use flate2::read::GzDecoder;
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};
use tar::Archive;

/// Parsed arguments for `cargo xtask release publish`.
#[derive(Debug, Clone)]
pub(crate) struct PublishOptions {
    pub(crate) channel: String,
    pub(crate) version: String,
    pub(crate) revision: String,
    pub(crate) input: Option<PathBuf>,
    pub(crate) output: PathBuf,
}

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
        return Err(format!(
            "release mac-bundle {:?}: unexpected flag",
            rest[idx]
        ));
    }
    let dir = rest
        .get(idx + 1)
        .ok_or("release mac-bundle --stage-archives: expected dir")?;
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

/// Parse CLI args and execute `cargo xtask release publish <nightly|stable> ...`.
pub(crate) fn run_publish_cli(
    root: &Path,
    runner: &dyn Runner,
    channel: &str,
    rest: &[&str],
) -> BuildResult<()> {
    let opts = parse_publish_args(channel, rest)?;
    run_publish(root, runner, &opts)
}

#[derive(Default)]
struct PublishDraft {
    version: Option<String>,
    revision: Option<String>,
    input: Option<PathBuf>,
    output: Option<PathBuf>,
}

fn parse_publish_args(channel: &str, args: &[&str]) -> BuildResult<PublishOptions> {
    if !matches!(channel, "nightly" | "stable") {
        return Err(format!(
            "release publish channel {channel:?}: expected nightly or stable"
        ));
    }
    let (mut draft, mut idx) = (PublishDraft::default(), 0);
    while idx < args.len() {
        idx = consume_publish_arg(args, idx, &mut draft)?;
    }
    finalize_publish_options(channel, draft)
}

fn finalize_publish_options(channel: &str, draft: PublishDraft) -> BuildResult<PublishOptions> {
    Ok(PublishOptions {
        channel: channel.to_owned(),
        version: draft
            .version
            .ok_or("release publish: expected --version <ver>")?,
        revision: draft
            .revision
            .ok_or("release publish: expected --revision <sha>")?,
        input: draft.input,
        output: draft.output.unwrap_or_else(|| PathBuf::from("dist")),
    })
}

fn consume_publish_arg(args: &[&str], idx: usize, draft: &mut PublishDraft) -> BuildResult<usize> {
    let val = args
        .get(idx + 1)
        .ok_or_else(|| format!("release publish {}: expected value", args[idx]))?;
    match args[idx] {
        "--version" => draft.version = Some((*val).to_owned()),
        "--revision" => draft.revision = Some((*val).to_owned()),
        "--input" => draft.input = Some(PathBuf::from(val)),
        "--output" => draft.output = Some(PathBuf::from(val)),
        other => return Err(format!("release publish {other:?}: unexpected flag")),
    }
    Ok(idx + 2)
}

/// Collect, verify, and atomically publish a draft-to-immutable GitHub release (`--latest=false`).
pub(crate) fn run_publish(
    root: &Path,
    runner: &dyn Runner,
    opts: &PublishOptions,
) -> BuildResult<()> {
    verify_publish_revision(root, runner, &opts.revision)?;
    let out_dir = root.join(&opts.output);
    if let Some(input) = &opts.input {
        driver::collect(root, runner, &opts.version, &root.join(input), &out_dir)?;
    }
    driver::verify_release(root, runner, &opts.version, &out_dir)?;
    let tag = release_tag(&opts.channel, &opts.version, &opts.revision)?;
    publish_github_release(root, runner, opts, &tag, &out_dir)
}

fn verify_publish_revision(root: &Path, runner: &dyn Runner, revision: &str) -> BuildResult<()> {
    if !hex_digest(revision, 40) {
        return Err(format!(
            "release publish revision {revision:?}: expected 40-char hex"
        ));
    }
    let head = runner.output(root, "git", &["rev-parse", "HEAD"])?;
    if head.trim() != revision {
        return Err(format!(
            "release publish: HEAD {} does not match {revision}",
            head.trim()
        ));
    }
    let anc = ["merge-base", "--is-ancestor", "HEAD", "origin/rust"];
    runner
        .output(root, "git", &anc)
        .map_err(|_| "release publish: expected HEAD on origin/rust".to_string())?;
    Ok(())
}

pub(crate) fn release_tag(channel: &str, version: &str, revision: &str) -> BuildResult<String> {
    match channel {
        "nightly" => Ok(format!("rust-nightly-{version}-{}", &revision[..12])),
        "stable" => Ok(format!("rust-v{version}")),
        other => Err(format!(
            "release channel {other:?}: expected nightly or stable"
        )),
    }
}

fn publish_github_release(
    root: &Path,
    runner: &dyn Runner,
    opts: &PublishOptions,
    tag: &str,
    out_dir: &Path,
) -> BuildResult<()> {
    let assets = all_files(out_dir)?;
    if assets.is_empty() {
        return Err(format!(
            "release publish: no assets in {}",
            out_dir.display()
        ));
    }
    let create = build_gh_create_args(opts, tag, &assets);
    let refs: Vec<&str> = create.iter().map(String::as_str).collect();
    execute(runner, root, &refs)?;
    finalize_github_release(root, runner, tag)
}

fn finalize_github_release(root: &Path, runner: &dyn Runner, tag: &str) -> BuildResult<()> {
    execute(
        runner,
        root,
        &[
            "gh",
            "release",
            "edit",
            tag,
            "--draft=false",
            "--latest=false",
        ],
    )
}

fn build_gh_create_args(opts: &PublishOptions, tag: &str, assets: &[PathBuf]) -> Vec<String> {
    let mut args = vec!["gh".into(), "release".into(), "create".into(), tag.into()];
    args.extend(assets.iter().map(|p| p.to_string_lossy().into_owned()));
    args.extend(["--draft".into(), "--latest=false".into()]);
    if opts.channel == "nightly" {
        args.push("--prerelease".into());
    }
    args.extend([
        "--target".into(),
        opts.revision.clone(),
        "--title".into(),
        format!("Oblikovati Rust {}", opts.version),
        "--generate-notes".into(),
    ]);
    args
}
