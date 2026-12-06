// SPDX-License-Identifier: GPL-2.0-only
//! Pre-push verification and commit-bound gate receipt (`cargo xtask pr-ready`).

use crate::{
    gate_stages::{self, GateOptions, GateOutcome},
    git_check,
    process::{BuildResult, Runner, execute},
    tree::write_text,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};

const DEFAULT_BASE_REF: &str = "origin/rust-work";
const RECEIPT_REL_PATH: &str = "target/quality/gate-receipt.json";
const RECEIPT_SCHEMA_VERSION: u32 = 1;

/// Parsed CLI options for `cargo xtask pr-ready`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PrReadyOptions {
    pub(crate) base_ref: String,
    pub(crate) software_vulkan: bool,
    pub(crate) enforce_global_ratchets: bool,
}

/// Tamper-evident local gate receipt bound to the exact `HEAD` commit and tree SHA.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) struct GateReceipt {
    pub(crate) schema_version: u32,
    pub(crate) head_commit: String,
    pub(crate) tree_sha: String,
    pub(crate) base_ref: String,
    pub(crate) base_commit: String,
    pub(crate) renderer_mode: String,
    pub(crate) display_mode: String,
    pub(crate) display_slots: usize,
    pub(crate) stage_durations_ms: BTreeMap<String, u64>,
    pub(crate) crate_coverage_pct: BTreeMap<String, f64>,
    pub(crate) jscpd_duplication_pct: Option<f64>,
}

struct GitBinding {
    head_commit: String,
    tree_sha: String,
    base_commit: String,
}

/// Dispatch `cargo xtask pr-ready [--base <ref>] [--software-vulkan]`.
pub(crate) fn run(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    let opts = parse_args(args)?;
    run_with_options(root, runner, &opts).map(|_| ())
}

/// Execute upstream fetch, merge-cleanliness verification, `git-check`, 4-stage gate, and receipt write.
pub(crate) fn run_with_options(
    root: &Path,
    runner: &dyn Runner,
    opts: &PrReadyOptions,
) -> BuildResult<GateReceipt> {
    let binding = preflight_git(root, runner, &opts.base_ref)?;
    git_check::run(root, runner, &["--base", &opts.base_ref])?;
    let gate_opts = GateOptions {
        software_vulkan: opts.software_vulkan,
        git_base: Some(opts.base_ref.clone()),
        enforce_global_ratchets: opts.enforce_global_ratchets,
    };
    let outcome = gate_stages::run_gate(root, runner, &gate_opts)?;
    let receipt = build_receipt(&opts.base_ref, binding, outcome);
    write_receipt(root, &receipt)?;
    Ok(receipt)
}

pub(crate) fn parse_args(args: &[&str]) -> BuildResult<PrReadyOptions> {
    let mut base_ref = DEFAULT_BASE_REF.to_owned();
    let mut software_vulkan = false;
    let mut idx = 0;
    while idx < args.len() {
        idx = consume_arg(args, idx, &mut base_ref, &mut software_vulkan)?;
    }
    Ok(PrReadyOptions {
        base_ref,
        software_vulkan,
        enforce_global_ratchets: true,
    })
}

fn consume_arg(
    args: &[&str],
    idx: usize,
    base_ref: &mut String,
    software_vulkan: &mut bool,
) -> BuildResult<usize> {
    match args[idx] {
        "--software-vulkan" => {
            *software_vulkan = true;
            Ok(idx + 1)
        }
        "--base" => parse_base_value(args, idx, base_ref),
        other => Err(format!(
            "pr-ready {other:?}: expected [--base <ref>] [--software-vulkan]"
        )),
    }
}

fn parse_base_value(args: &[&str], idx: usize, base_ref: &mut String) -> BuildResult<usize> {
    let value = args
        .get(idx + 1)
        .filter(|v| !v.is_empty() && !v.starts_with('-'))
        .ok_or("pr-ready --base: expected a git ref")?;
    *base_ref = (*value).to_owned();
    Ok(idx + 2)
}

fn preflight_git(root: &Path, runner: &dyn Runner, base_ref: &str) -> BuildResult<GitBinding> {
    fetch_upstream(root, runner, base_ref)?;
    verify_clean_worktree(root, runner)?;
    let head_commit = rev_parse(root, runner, "HEAD")?;
    let tree_sha = rev_parse(root, runner, "HEAD^{tree}")?;
    let base_commit = rev_parse(root, runner, base_ref)?;
    verify_ancestor(root, runner, base_ref, &base_commit, &head_commit)?;
    Ok(GitBinding {
        head_commit,
        tree_sha,
        base_commit,
    })
}

fn fetch_upstream(root: &Path, runner: &dyn Runner, base_ref: &str) -> BuildResult<()> {
    let Some((remote, _)) = base_ref.split_once('/') else {
        return Ok(());
    };
    if runner
        .output(root, "git", &["remote", "get-url", remote])
        .is_ok()
    {
        execute(runner, root, &["git", "fetch", remote])?;
    }
    Ok(())
}

fn verify_clean_worktree(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let status = runner.output(root, "git", &["status", "--porcelain"])?;
    if !status.trim().is_empty() {
        return Err(
            "pr-ready: working tree is dirty; commit or stash all changes before running pr-ready"
                .into(),
        );
    }
    let unmerged = runner.output(root, "git", &["ls-files", "--unmerged"])?;
    if !unmerged.trim().is_empty() {
        return Err("pr-ready: unresolved merge conflicts detected in git index".into());
    }
    Ok(())
}

fn rev_parse(root: &Path, runner: &dyn Runner, rev: &str) -> BuildResult<String> {
    let raw = runner.output(root, "git", &["rev-parse", "--verify", rev])?;
    let sha = raw.trim();
    if sha.is_empty() {
        return Err(format!("git rev-parse {rev:?}: expected a non-empty SHA"));
    }
    Ok(sha.to_owned())
}

fn verify_ancestor(
    root: &Path,
    runner: &dyn Runner,
    base_ref: &str,
    base_commit: &str,
    head_commit: &str,
) -> BuildResult<()> {
    let cmd = ["merge-base", "--is-ancestor", base_commit, head_commit];
    if runner.output(root, "git", &cmd).is_err() {
        return Err(format!(
            "pr-ready: HEAD ({head_commit}) does not contain {base_ref} ({base_commit}); merge or rebase {base_ref} first"
        ));
    }
    Ok(())
}

fn build_receipt(base_ref: &str, binding: GitBinding, outcome: GateOutcome) -> GateReceipt {
    GateReceipt {
        schema_version: RECEIPT_SCHEMA_VERSION,
        head_commit: binding.head_commit,
        tree_sha: binding.tree_sha,
        base_ref: base_ref.to_owned(),
        base_commit: binding.base_commit,
        renderer_mode: outcome.renderer_mode,
        display_mode: outcome.display_mode,
        display_slots: outcome.display_slots,
        stage_durations_ms: outcome.stage_durations_ms,
        crate_coverage_pct: outcome.crate_coverage_pct,
        jscpd_duplication_pct: outcome.jscpd_duplication_pct,
    }
}

fn write_receipt(root: &Path, receipt: &GateReceipt) -> BuildResult<()> {
    let path = root.join(RECEIPT_REL_PATH);
    let mut json = serde_json::to_string_pretty(receipt)
        .map_err(|err| format!("serialize gate receipt: {err}"))?;
    json.push('\n');
    write_text(&path, &json)?;
    println!("Wrote commit-bound gate receipt: {}", path.display());
    Ok(())
}

#[cfg(test)]
mod tests;
