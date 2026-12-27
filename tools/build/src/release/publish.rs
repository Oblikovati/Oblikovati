// SPDX-License-Identifier: GPL-2.0-only
//! Atomic release publication: verify artifacts, emit signed manifests & repos, upload draft, finalize.

use super::{
    merge_feeds::{merge_peer_manifests_into_out_dir, resolve_signing_seed},
    publish_manifests::{
        emit_optional_linux_repos, emit_package_manager_manifests, emit_signed_update_manifest,
        refresh_checksums,
    },
};
use crate::{
    driver,
    platform::ReleasePlatform,
    process::{BuildResult, Runner, execute},
    release_config::hex_digest,
    tree::all_files,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const GITHUB_DOWNLOAD_BASE: &str = "https://github.com/Oblikovati/Oblikovati/releases/download";
const DEFAULT_REPO_BASE: &str = "https://packages.oblikovati.org";

/// Parsed arguments for `cargo xtask release publish`.
#[derive(Debug, Clone)]
pub(crate) struct PublishOptions {
    pub(crate) channel: String,
    pub(crate) platform: ReleasePlatform,
    pub(crate) version: String,
    pub(crate) revision: String,
    pub(crate) input: Option<PathBuf>,
    pub(crate) output: PathBuf,
    pub(crate) manifests_out: PathBuf,
    pub(crate) repo_out: Option<PathBuf>,
    pub(crate) repo_base_url: String,
    pub(crate) signing_key_file: Option<PathBuf>,
    pub(crate) gpg_key: Option<String>,
    pub(crate) keyring_pub: Option<PathBuf>,
}

#[derive(Default)]
struct PublishDraft {
    platform: ReleasePlatform,
    version: Option<String>,
    revision: Option<String>,
    input: Option<PathBuf>,
    output: Option<PathBuf>,
    manifests_out: Option<PathBuf>,
    repo_out: Option<PathBuf>,
    repo_base_url: Option<String>,
    signing_key_file: Option<PathBuf>,
    gpg_key: Option<String>,
    keyring_pub: Option<PathBuf>,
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

fn consume_publish_arg(args: &[&str], idx: usize, draft: &mut PublishDraft) -> BuildResult<usize> {
    let val = args
        .get(idx + 1)
        .ok_or_else(|| format!("release publish {}: expected value", args[idx]))?;
    match args[idx] {
        "--platform" => draft.platform = ReleasePlatform::parse(val)?,
        "--version" => draft.version = Some((*val).to_owned()),
        "--revision" => draft.revision = Some((*val).to_owned()),
        "--input" => draft.input = Some(PathBuf::from(val)),
        "--output" => draft.output = Some(PathBuf::from(val)),
        "--manifests-out" => draft.manifests_out = Some(PathBuf::from(val)),
        "--repo-out" => draft.repo_out = Some(PathBuf::from(val)),
        "--repo-base-url" => draft.repo_base_url = Some((*val).to_owned()),
        "--signing-key-file" => draft.signing_key_file = Some(PathBuf::from(val)),
        "--gpg-key" => draft.gpg_key = Some((*val).to_owned()),
        "--keyring-pub" => draft.keyring_pub = Some(PathBuf::from(val)),
        other => return Err(format!("release publish {other:?}: unexpected flag")),
    }
    Ok(idx + 2)
}

fn finalize_publish_options(channel: &str, d: PublishDraft) -> BuildResult<PublishOptions> {
    let version = d.version.ok_or("publish: expected --version <ver>")?;
    let revision = d.revision.ok_or("publish: expected --revision <sha>")?;
    let default_m = PathBuf::from("target/release-publish/pkg-manifests");
    let repo_base_url = d.repo_base_url.unwrap_or_else(|| DEFAULT_REPO_BASE.into());
    Ok(PublishOptions {
        channel: channel.to_owned(),
        platform: d.platform,
        version,
        revision,
        input: d.input,
        output: d.output.unwrap_or_else(|| PathBuf::from("dist")),
        manifests_out: d.manifests_out.unwrap_or(default_m),
        repo_out: d.repo_out,
        repo_base_url,
        signing_key_file: d.signing_key_file,
        gpg_key: d.gpg_key,
        keyring_pub: d.keyring_pub,
    })
}

/// Collect, verify, generate update/package manifests & optional repos, upload draft, and finalize.
pub(crate) fn run_publish(
    root: &Path,
    runner: &dyn Runner,
    opts: &PublishOptions,
) -> BuildResult<()> {
    verify_publish_revision(root, runner, &opts.revision)?;
    let out_dir = collect_and_verify(root, runner, opts)?;
    let tag = release_tag(&opts.channel, &opts.version, &opts.revision)?;
    let url_base = format!("{GITHUB_DOWNLOAD_BASE}/{tag}");
    // All manifest, checksum, and repo generation runs strictly BEFORE `--draft=false`.
    emit_signed_update_manifest(root, runner, opts, &out_dir, &url_base)?;
    emit_package_manager_manifests(root, opts, &out_dir, &url_base)?;
    emit_optional_linux_repos(root, runner, opts, &out_dir)?;
    refresh_checksums(&out_dir)?;
    publish_github_release(root, runner, opts, &tag, &out_dir)
}

fn collect_and_verify(
    root: &Path,
    runner: &dyn Runner,
    opts: &PublishOptions,
) -> BuildResult<PathBuf> {
    let out_dir = resolve_rel(root, &opts.output);
    if let Some(input) = &opts.input {
        driver::collect_for_platform(
            root,
            runner,
            &opts.version,
            opts.platform,
            &resolve_rel(root, input),
            &out_dir,
        )?;
    }
    driver::verify_release_for_platform(root, runner, &opts.version, opts.platform, &out_dir)?;
    Ok(out_dir)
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
    if opts.platform != ReleasePlatform::All && github_release_exists(root, runner, tag) {
        return append_to_existing_github_release(root, runner, opts, tag, out_dir);
    }
    let assets = require_release_assets(out_dir)?;
    let create = build_gh_create_args(opts, tag, &assets);
    let refs: Vec<&str> = create.iter().map(String::as_str).collect();
    execute(runner, root, &refs)?;
    finalize_github_release(root, runner, tag)
}

fn github_release_exists(root: &Path, runner: &dyn Runner, tag: &str) -> bool {
    runner
        .output(root, "gh", &["release", "view", tag, "--json", "tagName"])
        .is_ok()
}

fn append_to_existing_github_release(
    root: &Path,
    runner: &dyn Runner,
    opts: &PublishOptions,
    tag: &str,
    out_dir: &Path,
) -> BuildResult<()> {
    let peer_dir = download_peer_manifests(root, runner, tag)?;
    let seed = resolve_signing_seed(root, opts.signing_key_file.as_deref())?;
    merge_peer_manifests_into_out_dir(&peer_dir, out_dir, opts.platform, &seed)?;
    refresh_checksums(out_dir)?;
    let assets = require_release_assets(out_dir)?;
    let upload = build_gh_upload_args(tag, &assets);
    let refs: Vec<&str> = upload.iter().map(String::as_str).collect();
    execute(runner, root, &refs)?;
    finalize_github_release(root, runner, tag)
}

fn download_peer_manifests(root: &Path, runner: &dyn Runner, tag: &str) -> BuildResult<PathBuf> {
    let peer_dir = root.join("target/release-publish/peer-manifests");
    if peer_dir.exists() {
        fs::remove_dir_all(&peer_dir).map_err(|e| format!("{}: {e}", peer_dir.display()))?;
    }
    fs::create_dir_all(&peer_dir).map_err(|e| format!("{}: {e}", peer_dir.display()))?;
    let peer_str = peer_dir.to_string_lossy().into_owned();
    let mut args = vec![
        "gh",
        "release",
        "download",
        tag,
        "--pattern",
        "*-manifest-*.json",
    ];
    args.extend(["--dir", &peer_str, "--clobber"]);
    let _ = execute(runner, root, &args);
    Ok(peer_dir)
}

fn require_release_assets(out_dir: &Path) -> BuildResult<Vec<PathBuf>> {
    let assets = all_files(out_dir)?;
    if assets.is_empty() {
        return Err(format!(
            "release publish: no assets in {}",
            out_dir.display()
        ));
    }
    Ok(assets)
}

fn build_gh_upload_args(tag: &str, assets: &[PathBuf]) -> Vec<String> {
    let mut args = vec!["gh".into(), "release".into(), "upload".into(), tag.into()];
    args.extend(assets.iter().map(|p| p.to_string_lossy().into_owned()));
    args.push("--clobber".into());
    args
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

pub(super) fn resolve_rel(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}
