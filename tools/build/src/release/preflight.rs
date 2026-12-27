// SPDX-License-Identifier: GPL-2.0-only
//! Release preflight (`CHANGELOG.md`, clean tree, git tags/ancestry, pins) and request preparation.

use crate::{
    driver, git_check,
    platform::{ReleasePlatform, validate_version},
    process::{BuildResult, Runner},
    release_config::hex_digest,
    tree::read_text,
};
use std::{fs::OpenOptions, io::Write, path::Path};

/// Options for `cargo xtask release request`.
#[derive(Debug, Default)]
pub(crate) struct RequestOptions {
    pub(crate) platform: ReleasePlatform,
    pub(crate) force: bool,
    pub(crate) require_branch: Option<String>,
    pub(crate) require_enabled: Option<String>,
    pub(crate) skip_if_previewed: bool,
    pub(crate) github_output: Option<String>,
}

/// Parse CLI args and execute `cargo xtask release preflight <build|nightly|stable> [--revision <sha>]`.
pub(crate) fn run_preflight_cli(
    root: &Path,
    runner: &dyn Runner,
    mode: &str,
    rest: &[&str],
) -> BuildResult<()> {
    let revision = match rest {
        [] => None,
        ["--revision", rev] => Some(*rev),
        _ => {
            return Err(format!(
                "release preflight {rest:?}: expected optional --revision <sha>"
            ));
        }
    };
    run_preflight(root, runner, mode, revision)
}

/// Validate `CHANGELOG.md`, git revision/ancestry/cleanliness, workspace pins, and SDK releases.
pub(crate) fn run_preflight(
    root: &Path,
    runner: &dyn Runner,
    mode: &str,
    revision: Option<&str>,
) -> BuildResult<()> {
    let gate = parse_preflight_mode(mode)?;
    let publish = gate != driver::PreflightGate::Build;
    git_check::check_changelog(root)?;
    if publish {
        require_changelog_entries(root)?;
        require_clean_full_rust_checkout(root, runner)?;
    }
    if let Some(sha) = revision {
        verify_exact_revision(root, runner, sha, publish)?;
    }
    driver::preflight_gate(root, runner, gate).map(|_| ())
}

fn parse_preflight_mode(mode: &str) -> BuildResult<driver::PreflightGate> {
    match mode {
        "build" => Ok(driver::PreflightGate::Build),
        "nightly" => Ok(driver::PreflightGate::Preview),
        "stable" => Ok(driver::PreflightGate::Stable),
        _ => Err(format!(
            "release preflight mode {mode:?}: expected build, nightly, or stable"
        )),
    }
}

fn require_changelog_entries(root: &Path) -> BuildResult<()> {
    let text = read_text(&root.join("CHANGELOG.md"))?;
    let has_entry = text
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != "## [Unreleased]")
        .skip(1)
        .take_while(|line| !line.starts_with("## ["))
        .any(|line| line.starts_with("- "));
    if !has_entry {
        return Err(
            "CHANGELOG.md: expected at least one entry under `## [Unreleased]` before release"
                .into(),
        );
    }
    Ok(())
}

fn require_clean_full_rust_checkout(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let dirty = runner.output(root, "git", &["status", "--porcelain"])?;
    if !dirty.trim().is_empty() {
        return Err("release preflight: expected a clean working tree".into());
    }
    let shallow = runner.output(root, "git", &["rev-parse", "--is-shallow-repository"])?;
    if shallow.trim() != "false" {
        return Err("release preflight: expected full Git history and tags".into());
    }
    runner
        .output(
            root,
            "git",
            &["merge-base", "--is-ancestor", "HEAD", "origin/rust"],
        )
        .map_err(|_| {
            "release preflight: expected HEAD to be an ancestor of origin/rust".to_string()
        })?;
    Ok(())
}

fn verify_exact_revision(
    root: &Path,
    runner: &dyn Runner,
    sha: &str,
    rust_only: bool,
) -> BuildResult<()> {
    if !hex_digest(sha, 40) {
        return Err(format!(
            "release revision {sha:?}: expected a 40-digit lowercase hex commit SHA"
        ));
    }
    let head = runner.output(root, "git", &["rev-parse", "HEAD"])?;
    if head.trim() != sha {
        return Err(format!(
            "release revision: HEAD {} does not match requested {sha}",
            head.trim()
        ));
    }
    verify_branch_ancestry(root, runner, rust_only)
}

fn verify_branch_ancestry(root: &Path, runner: &dyn Runner, rust_only: bool) -> BuildResult<()> {
    let is_anc = |branch| {
        runner
            .output(
                root,
                "git",
                &["merge-base", "--is-ancestor", "HEAD", branch],
            )
            .is_ok()
    };
    if is_anc("origin/rust") || (!rust_only && is_anc("origin/rust-work")) {
        return Ok(());
    }
    Err("release revision: expected HEAD on origin/rust (or origin/rust-work for build)".into())
}

/// Parse CLI args and execute `cargo xtask release request <nightly|stable> [options]`.
pub(crate) fn run_request_cli(
    root: &Path,
    runner: &dyn Runner,
    channel: &str,
    rest: &[&str],
) -> BuildResult<()> {
    let opts = parse_request_args(rest)?;
    run_request(root, runner, channel, &opts)
}

fn parse_request_args(args: &[&str]) -> BuildResult<RequestOptions> {
    let mut opts = RequestOptions::default();
    let mut idx = 0;
    while idx < args.len() {
        idx = consume_request_arg(args, idx, &mut opts)?;
    }
    Ok(opts)
}

fn consume_request_arg(args: &[&str], idx: usize, opts: &mut RequestOptions) -> BuildResult<usize> {
    match args[idx] {
        "--skip-if-previewed" => set_flag(&mut opts.skip_if_previewed, idx),
        "--force" => set_flag(&mut opts.force, idx),
        "--platform" => {
            let val = args
                .get(idx + 1)
                .ok_or("release request --platform: expected value")?;
            opts.platform = ReleasePlatform::parse(val)?;
            Ok(idx + 2)
        }
        "--require-branch" => take_opt(args, idx, &mut opts.require_branch),
        "--require-enabled" => take_opt(args, idx, &mut opts.require_enabled),
        "--github-output" => take_opt(args, idx, &mut opts.github_output),
        other => Err(format!("release request {other:?}: unexpected flag")),
    }
}

fn set_flag(slot: &mut bool, idx: usize) -> BuildResult<usize> {
    *slot = true;
    Ok(idx + 1)
}

fn take_opt(args: &[&str], idx: usize, slot: &mut Option<String>) -> BuildResult<usize> {
    let val = args
        .get(idx + 1)
        .ok_or_else(|| format!("release request {}: expected value", args[idx]))?;
    *slot = Some((*val).to_owned());
    Ok(idx + 2)
}

struct HeadPreviewState {
    already_previewed: bool,
    existing_version: Option<String>,
}

/// Execute release request preparation, optionally writing `GITHUB_OUTPUT` fields.
pub(crate) fn run_request(
    root: &Path,
    runner: &dyn Runner,
    channel: &str,
    opts: &RequestOptions,
) -> BuildResult<()> {
    check_request_guards(opts)?;
    let Some(reuse_version) = check_preview_skip(root, runner, opts)? else {
        return Ok(());
    };
    run_preflight(root, runner, channel, None)?;
    driver::release_request(root, runner, channel)?;
    emit_request_outputs(
        root,
        opts.github_output.as_deref(),
        reuse_version.as_deref(),
    )
}

fn check_preview_skip(
    root: &Path,
    runner: &dyn Runner,
    opts: &RequestOptions,
) -> BuildResult<Option<Option<String>>> {
    if !opts.skip_if_previewed {
        return Ok(Some(None));
    }
    let preview = inspect_head_preview(root, runner, opts.platform)?;
    if preview.already_previewed && !opts.force {
        println!("This commit already has a Rust preview.");
        write_github_outputs(opts.github_output.as_deref(), &[("proceed", "false")])?;
        return Ok(None);
    }
    Ok(Some(preview.existing_version))
}

fn check_request_guards(opts: &RequestOptions) -> BuildResult<()> {
    if let Some(enabled) = &opts.require_enabled
        && enabled != "true"
    {
        return Err("Rust publication is disabled until R9".into());
    }
    if let Some(expected_ref) = &opts.require_branch {
        let actual = std::env::var("GITHUB_REF").unwrap_or_default();
        if actual != *expected_ref {
            return Err(format!(
                "release branch {actual:?}: expected {expected_ref:?}"
            ));
        }
    }
    Ok(())
}

const GH_RELEASE_LIST_ARGS: &[&str] = &[
    "release",
    "list",
    "--limit",
    "1000",
    "--json",
    "tagName,isDraft",
];

fn inspect_head_preview(
    root: &Path,
    runner: &dyn Runner,
    platform: ReleasePlatform,
) -> BuildResult<HeadPreviewState> {
    let raw = runner.output(root, "gh", GH_RELEASE_LIST_ARGS)?;
    let list: Vec<serde_json::Value> =
        serde_json::from_str(&raw).map_err(|err| format!("gh release list JSON: {err}"))?;
    let Some(tag) = find_head_nightly_tag(root, runner, &list)? else {
        return Ok(HeadPreviewState {
            already_previewed: false,
            existing_version: None,
        });
    };
    Ok(HeadPreviewState {
        already_previewed: release_covers_platform(root, runner, &tag, platform),
        existing_version: extract_nightly_tag_version(&tag),
    })
}

fn find_head_nightly_tag(
    root: &Path,
    runner: &dyn Runner,
    releases: &[serde_json::Value],
) -> BuildResult<Option<String>> {
    let candidates: Vec<&str> = releases.iter().filter_map(nightly_tag_name).collect();
    if candidates.is_empty() {
        return Ok(None);
    }
    let head = runner.output(root, "git", &["rev-parse", "HEAD"])?;
    for tag in candidates {
        let tagged = runner.output(root, "git", &["rev-parse", &format!("{tag}^{{commit}}")])?;
        if tagged.trim() == head.trim() {
            return Ok(Some(tag.to_owned()));
        }
    }
    Ok(None)
}

fn nightly_tag_name(item: &serde_json::Value) -> Option<&str> {
    let draft = item.get("isDraft").and_then(serde_json::Value::as_bool)?;
    let tag = item.get("tagName").and_then(serde_json::Value::as_str)?;
    (!draft && tag.starts_with("rust-nightly-")).then_some(tag)
}

fn release_covers_platform(
    root: &Path,
    runner: &dyn Runner,
    tag: &str,
    platform: ReleasePlatform,
) -> bool {
    let Ok(raw) = runner.output(root, "gh", &["release", "view", tag, "--json", "assets"]) else {
        return true;
    };
    if raw.trim().is_empty() {
        return true;
    }
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return false;
    };
    let names = extract_asset_names(&val);
    evaluate_platform_coverage(&names, platform)
}

fn extract_asset_names(val: &serde_json::Value) -> Vec<String> {
    val.get("assets")
        .and_then(serde_json::Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.get("name").and_then(serde_json::Value::as_str))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn evaluate_platform_coverage(names: &[String], platform: ReleasePlatform) -> bool {
    let per_plat = [
        "release-manifest-linux.json",
        "release-manifest-windows.json",
        "release-manifest-macos.json",
    ];
    let has_per_plat = per_plat.iter().any(|m| names.iter().any(|n| n == m));
    if !has_per_plat && names.iter().any(|n| n == "release-manifest.json") {
        return true;
    }
    match platform {
        ReleasePlatform::All => per_plat.iter().all(|m| names.iter().any(|n| n == m)),
        specific => names
            .iter()
            .any(|n| n == specific.release_manifest_filename()),
    }
}

fn extract_nightly_tag_version(tag: &str) -> Option<String> {
    let rest = tag.strip_prefix("rust-nightly-")?;
    let (ver, _sha) = rest.rsplit_once('-')?;
    validate_version(ver).ok().map(|()| ver.to_owned())
}

fn emit_request_outputs(
    root: &Path,
    output_path: Option<&str>,
    reuse_version: Option<&str>,
) -> BuildResult<()> {
    let raw = read_text(&root.join("target/release-request.json"))?;
    let val: serde_json::Value =
        serde_json::from_str(&raw).map_err(|err| format!("release-request.json: {err}"))?;
    let commit = val["commit"].as_str().unwrap_or_default();
    let computed = val["version"].as_str().unwrap_or_default();
    let version = reuse_version.unwrap_or(computed);
    write_github_outputs(
        output_path,
        &[
            ("revision", commit),
            ("version", version),
            ("proceed", "true"),
        ],
    )
}

fn write_github_outputs(path: Option<&str>, pairs: &[(&str, &str)]) -> BuildResult<()> {
    let Some(path) = path else {
        return Ok(());
    };
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|err| format!("open {path}: {err}"))?;
    for (k, v) in pairs {
        writeln!(file, "{k}={v}").map_err(|err| format!("write {path}: {err}"))?;
    }
    Ok(())
}
