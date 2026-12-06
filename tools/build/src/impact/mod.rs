// SPDX-License-Identifier: GPL-2.0-only
//! Git-diff and reverse Cargo DAG impact engine (`cargo xtask affected`).

mod graph;

pub(crate) use graph::load_root_metadata;
pub use graph::{CrateNode, WorkspaceGraph, load_workspace_graph};

use crate::process::{BuildResult, Runner};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::Path};

const ESCALATION_FILES: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    ".cargo/config.toml",
    ".config/nextest.toml",
    "release.toml",
    "rust-toolchain.toml",
    "rust-toolchain",
    "Makefile",
    ".kache.toml",
    "architecture/allowed-not-applicable.toml",
];

/// Structured Git-diff and reverse Cargo DAG impact report.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImpactReport {
    pub base_ref: String,
    pub changed_files: Vec<String>,
    pub docs_only: bool,
    pub full_workspace: bool,
    pub escalation_reasons: Vec<String>,
    pub directly_changed_crates: Vec<String>,
    pub headless_crates: Vec<String>,
    pub display_crates: Vec<String>,
    pub wasm_impacted: bool,
}

impl ImpactReport {
    /// Return all affected crates sorted deterministically (headless + display).
    /// Example: `let crates = report.all_crates();`.
    pub fn all_crates(&self) -> Vec<String> {
        let mut all: BTreeSet<&str> = BTreeSet::new();
        for name in &self.headless_crates {
            all.insert(name);
        }
        for name in &self.display_crates {
            all.insert(name);
        }
        all.into_iter().map(str::to_owned).collect()
    }
}

/// Dispatch `cargo xtask affected [--base <ref>] [--json]`.
pub(crate) fn run(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    let (base, json) = parse_affected_args(args)?;
    let report = analyze(root, runner, base.as_deref())?;
    if json {
        let text = serde_json::to_string_pretty(&report).map_err(|err| err.to_string())?;
        println!("{text}");
    } else {
        print!("{}", format_report(&report));
    }
    Ok(())
}

/// Analyze changed files in `root` against `base` (or default upstream ref) and root workspace DAG.
pub(crate) fn analyze(
    root: &Path,
    runner: &dyn Runner,
    base: Option<&str>,
) -> BuildResult<ImpactReport> {
    let metadata = load_root_metadata(root, runner)?;
    let graph = WorkspaceGraph::from_metadata(root, &metadata)?;
    let (base_ref, files) = collect_changed_files(root, runner, base)?;
    Ok(classify(&graph, &base_ref, &files))
}

/// Pure impact classifier over a workspace graph and repo-relative changed paths.
/// Example: `let report = oblikovati_build::impact::classify(&graph, "origin/rust-work", &files);`.
pub fn classify(graph: &WorkspaceGraph, base_ref: &str, changed_files: &[String]) -> ImpactReport {
    let normalized = normalize_paths(changed_files);
    let escalation_reasons = find_escalations(&normalized);
    let full_workspace = !escalation_reasons.is_empty();
    let direct = find_direct_crates(graph, &normalized);
    let affected = if full_workspace {
        graph.nodes.keys().cloned().collect()
    } else {
        graph.reverse_closure(&direct)
    };
    let (headless_crates, display_crates) = partition_crates(graph, &affected);
    let wasm_impacted = is_wasm_impacted(graph, &affected, &normalized, full_workspace);
    let docs_only = !normalized.is_empty()
        && !full_workspace
        && affected.is_empty()
        && normalized.iter().all(|path| is_doc_path(path));
    ImpactReport {
        base_ref: base_ref.to_owned(),
        changed_files: normalized,
        docs_only,
        full_workspace,
        escalation_reasons,
        directly_changed_crates: direct.into_iter().collect(),
        headless_crates,
        display_crates,
        wasm_impacted,
    }
}

/// Collect repo-relative changed files vs `base` merge-base plus staged, unstaged, and untracked.
pub(crate) fn collect_changed_files(
    root: &Path,
    runner: &dyn Runner,
    base: Option<&str>,
) -> BuildResult<(String, Vec<String>)> {
    let base_ref = resolve_base_ref(root, runner, base)?;
    let merge_base = runner
        .output(root, "git", &["merge-base", "HEAD", &base_ref])
        .ok()
        .map(|out| out.trim().to_owned())
        .filter(|sha| !sha.is_empty())
        .unwrap_or_else(|| base_ref.clone());
    let mut files = BTreeSet::new();
    collect_git_lines(
        root,
        runner,
        &["diff", "--name-only", &merge_base],
        &mut files,
    )?;
    collect_git_lines(
        root,
        runner,
        &["diff", "--name-only", "--cached"],
        &mut files,
    )?;
    collect_git_lines(
        root,
        runner,
        &["ls-files", "--others", "--exclude-standard"],
        &mut files,
    )?;
    Ok((base_ref, files.into_iter().collect()))
}

pub(crate) fn resolve_base_ref(
    root: &Path,
    runner: &dyn Runner,
    override_base: Option<&str>,
) -> BuildResult<String> {
    if let Some(explicit) = override_base {
        return Ok(explicit.to_owned());
    }
    for candidate in ["origin/rust-work", "origin/rust", "HEAD~1", "HEAD"] {
        if runner
            .output(
                root,
                "git",
                &["rev-parse", "--verify", "--quiet", candidate],
            )
            .is_ok()
        {
            return Ok(candidate.to_owned());
        }
    }
    Err("git base ref: expected origin/rust-work, origin/rust, or HEAD".into())
}

fn collect_git_lines(
    root: &Path,
    runner: &dyn Runner,
    args: &[&str],
    out: &mut BTreeSet<String>,
) -> BuildResult<()> {
    let raw = runner.output(root, "git", args)?;
    for line in raw.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            out.insert(trimmed.replace('\\', "/"));
        }
    }
    Ok(())
}

fn parse_affected_args(args: &[&str]) -> BuildResult<(Option<String>, bool)> {
    let mut base = None;
    let mut json = false;
    let mut idx = 0;
    while idx < args.len() {
        match args[idx] {
            "--json" => json = true,
            "--base" => {
                let value = args
                    .get(idx + 1)
                    .ok_or_else(|| "affected --base: expected a git ref".to_owned())?;
                base = Some((*value).to_owned());
                idx += 1;
            }
            other => {
                return Err(format!(
                    "affected {other:?}: expected [--base <ref>] [--json]"
                ));
            }
        }
        idx += 1;
    }
    Ok((base, json))
}

fn normalize_paths(files: &[String]) -> Vec<String> {
    let mut set = BTreeSet::new();
    for raw in files {
        let clean = raw.trim().replace('\\', "/");
        let clean = clean.strip_prefix("./").unwrap_or(&clean);
        if !clean.is_empty() {
            set.insert(clean.to_owned());
        }
    }
    set.into_iter().collect()
}

fn find_escalations(files: &[String]) -> Vec<String> {
    let mut reasons = Vec::new();
    for file in files {
        if ESCALATION_FILES.contains(&file.as_str()) || file.starts_with("tools/build/") {
            reasons.push(format!("workspace/toolchain edit: {file}"));
        }
    }
    reasons
}

fn find_direct_crates(graph: &WorkspaceGraph, files: &[String]) -> BTreeSet<String> {
    let mut direct = BTreeSet::new();
    for file in files {
        if let Some(owner) = graph.owner_of(file) {
            direct.insert(owner.to_owned());
        }
    }
    direct
}

fn partition_crates(
    graph: &WorkspaceGraph,
    affected: &BTreeSet<String>,
) -> (Vec<String>, Vec<String>) {
    let mut headless = Vec::new();
    let mut display = Vec::new();
    for name in affected {
        if graph.nodes.get(name).is_some_and(|n| n.requires_display) {
            display.push(name.clone());
        } else {
            headless.push(name.clone());
        }
    }
    (headless, display)
}

fn is_wasm_impacted(
    graph: &WorkspaceGraph,
    affected: &BTreeSet<String>,
    files: &[String],
    full_workspace: bool,
) -> bool {
    if full_workspace {
        return true;
    }
    if files
        .iter()
        .any(|f| f.starts_with("web/") || f == "tools/build/wasm-toolchain.toml")
    {
        return true;
    }
    let web_closure = graph.forward_closure("oblikovati-web");
    affected.iter().any(|name| web_closure.contains(name))
}

fn is_doc_path(path: &str) -> bool {
    path.ends_with(".md") || path == "LICENSE"
}

fn format_report(report: &ImpactReport) -> String {
    let mut out = format!(
        "Base: {}\nChanged files: {}\nDocs only: {}\nFull workspace: {}\nWasm impacted: {}\n",
        report.base_ref,
        report.changed_files.len(),
        report.docs_only,
        report.full_workspace,
        report.wasm_impacted
    );
    out.push_str(&format!(
        "Headless crates ({}): {}\nDisplay crates ({}): {}\n",
        report.headless_crates.len(),
        report.headless_crates.join(", "),
        report.display_crates.len(),
        report.display_crates.join(", ")
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::tests::FakeRunner;

    #[test]
    fn parses_cli_flags_and_collects_git_diff_and_untracked_files() {
        assert_eq!(
            parse_affected_args(&["--base", "origin/rust", "--json"]).unwrap(),
            (Some("origin/rust".into()), true)
        );
        assert!(parse_affected_args(&["--base"]).is_err());
        assert!(parse_affected_args(&["--unknown"]).is_err());

        let runner = FakeRunner::default();
        runner.replies.borrow_mut().extend([
            Ok("origin/rust-work\n".into()),
            Ok("deadbeef\n".into()),
            Ok("crates/sketch/src/lib.rs\n".into()),
            Ok("README.md\n".into()),
            Ok("crates/sketch/src/new_file.rs\n".into()),
        ]);
        let (base, files) = collect_changed_files(Path::new("."), &runner, None).unwrap();
        assert_eq!(base, "origin/rust-work");
        assert_eq!(
            files,
            [
                "README.md",
                "crates/sketch/src/lib.rs",
                "crates/sketch/src/new_file.rs"
            ]
        );
    }
}
