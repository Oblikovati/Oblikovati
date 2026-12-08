// SPDX-License-Identifier: GPL-2.0-only
//! Isolated Git worktree provisioning (`cargo xtask worktree new|list|clean`).

use crate::{
    env::shared_kache_dir,
    process::{BuildResult, Runner},
    tree::write_text,
};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WorktreeEntry {
    pub(crate) path: PathBuf,
    pub(crate) head: String,
    pub(crate) branch: Option<String>,
    pub(crate) prunable: bool,
}

/// Dispatch `cargo xtask worktree <new|list|clean> ...`.
pub(crate) fn run(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    match args {
        ["new", branch] => create_worktree(root, runner, branch, None),
        ["new", branch, "--base", base] => create_worktree(root, runner, branch, Some(base)),
        ["list"] => list_worktrees(root, runner),
        ["clean"] => clean_worktrees(root, runner),
        _ => Err(format!(
            "worktree {args:?}: expected new <branch> [--base <ref>] | list | clean"
        )),
    }
}

fn create_worktree(
    root: &Path,
    runner: &dyn Runner,
    branch: &str,
    base: Option<&str>,
) -> BuildResult<()> {
    let slug = branch_slug(branch)?;
    let common_dir = resolve_common_dir(root, runner)?;
    let repo_root = common_dir.parent().unwrap_or(root);
    write_text(&repo_root.join(".slim/.gitignore"), "*\n")?;
    let wt_path = repo_root.join(".slim/worktrees").join(&slug);
    add_git_worktree(root, runner, branch, base, &wt_path.to_string_lossy())?;
    let kache_dir = shared_kache_dir(repo_root, Some(&common_dir));
    print_worktree_ready(&wt_path, &kache_dir);
    Ok(())
}

fn print_worktree_ready(wt_path: &Path, kache_dir: &Path) {
    println!(
        "Worktree ready:\n  path: {}\n  CARGO_TARGET_DIR={}\n  KACHE_CACHE_DIR={}",
        wt_path.display(),
        wt_path.join("target").display(),
        kache_dir.display()
    );
}

fn add_git_worktree(
    root: &Path,
    runner: &dyn Runner,
    branch: &str,
    base: Option<&str>,
    wt: &str,
) -> BuildResult<()> {
    let branch_ref = format!("refs/heads/{branch}");
    let check = ["show-ref", "--verify", "--quiet", &branch_ref];
    if runner.output(root, "git", &check).is_ok() {
        runner.output(root, "git", &["worktree", "add", wt, branch])?;
        return Ok(());
    }
    let start = base.unwrap_or("HEAD");
    runner.output(root, "git", &["worktree", "add", "-b", branch, wt, start])?;
    Ok(())
}

fn list_worktrees(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let raw = runner.output(root, "git", &["worktree", "list", "--porcelain"])?;
    let entries = parse_porcelain(&raw);
    for entry in entries {
        let branch = entry.branch.as_deref().unwrap_or("(detached)");
        let target = entry.path.join("target");
        let target_state = if target.is_dir() { "present" } else { "empty" };
        println!(
            "{}  [{}]  head={}  target={} ({target_state})",
            entry.path.display(),
            branch,
            short_sha(&entry.head),
            target.display()
        );
    }
    Ok(())
}

fn clean_worktrees(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let raw = runner.output(root, "git", &["worktree", "list", "--porcelain"])?;
    let entries = parse_porcelain(&raw);
    let merge_ref = resolve_merge_ref(root, runner);
    for entry in entries.into_iter().skip(1) {
        clean_linked_entry(root, runner, &entry, &merge_ref)?;
    }
    runner.output(root, "git", &["worktree", "prune"])?;
    Ok(())
}

fn clean_linked_entry(
    root: &Path,
    runner: &dyn Runner,
    entry: &WorktreeEntry,
    merge_ref: &str,
) -> BuildResult<()> {
    if entry.prunable || !entry.path.exists() {
        return Ok(());
    }
    if !is_clean_worktree(runner, &entry.path) {
        println!("Skipping dirty worktree: {}", entry.path.display());
        return Ok(());
    }
    if !is_merged_commit(root, runner, &entry.head, merge_ref) {
        println!("Skipping unmerged worktree: {}", entry.path.display());
        return Ok(());
    }
    remove_target_and_worktree(root, runner, entry)
}

fn remove_target_and_worktree(
    root: &Path,
    runner: &dyn Runner,
    entry: &WorktreeEntry,
) -> BuildResult<()> {
    let target = entry.path.join("target");
    if target.is_dir() {
        std::fs::remove_dir_all(&target)
            .map_err(|err| format!("remove {}: {err}", target.display()))?;
    }
    let wt_str = entry.path.to_string_lossy();
    runner.output(root, "git", &["worktree", "remove", &wt_str])?;
    if let Some(branch) = &entry.branch {
        let _ = runner.output(root, "git", &["branch", "-d", branch]);
    }
    println!("Cleaned merged worktree: {}", entry.path.display());
    Ok(())
}

fn resolve_common_dir(root: &Path, runner: &dyn Runner) -> BuildResult<PathBuf> {
    let raw = runner.output(
        root,
        "git",
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("git-common-dir: expected a non-empty path".into());
    }
    Ok(PathBuf::from(trimmed))
}

fn resolve_merge_ref(root: &Path, runner: &dyn Runner) -> String {
    for candidate in ["origin/rust-work", "origin/rust", "HEAD"] {
        if runner
            .output(
                root,
                "git",
                &["rev-parse", "--verify", "--quiet", candidate],
            )
            .is_ok()
        {
            return candidate.to_owned();
        }
    }
    "HEAD".to_owned()
}

fn is_clean_worktree(runner: &dyn Runner, path: &Path) -> bool {
    runner
        .output(path, "git", &["status", "--porcelain"])
        .is_ok_and(|out| out.trim().is_empty())
}

fn is_merged_commit(root: &Path, runner: &dyn Runner, head: &str, merge_ref: &str) -> bool {
    if head.is_empty() {
        return false;
    }
    runner
        .output(
            root,
            "git",
            &["merge-base", "--is-ancestor", head, merge_ref],
        )
        .is_ok()
}

pub(crate) fn branch_slug(branch: &str) -> BuildResult<String> {
    let trimmed = branch.trim();
    if trimmed.is_empty() || trimmed.contains("..") || trimmed.starts_with('-') {
        return Err(format!(
            "branch {branch:?}: expected a valid non-empty branch name"
        ));
    }
    Ok(trimmed.replace('/', "-"))
}

pub(crate) fn parse_porcelain(raw: &str) -> Vec<WorktreeEntry> {
    let mut entries = Vec::new();
    let mut current: Option<WorktreeEntry> = None;
    for line in raw.lines() {
        step_porcelain_line(line, &mut current, &mut entries);
    }
    entries.extend(current);
    entries
}

fn step_porcelain_line(
    line: &str,
    current: &mut Option<WorktreeEntry>,
    entries: &mut Vec<WorktreeEntry>,
) {
    if line.trim().is_empty() {
        entries.extend(current.take());
        return;
    }
    apply_porcelain_line(line, current);
}

fn apply_porcelain_line(line: &str, current: &mut Option<WorktreeEntry>) {
    if let Some(path) = line.strip_prefix("worktree ") {
        *current = Some(WorktreeEntry {
            path: PathBuf::from(path.trim()),
            head: String::new(),
            branch: None,
            prunable: false,
        });
        return;
    }
    if let Some(entry) = current.as_mut() {
        apply_entry_field(line, entry);
    }
}

fn apply_entry_field(line: &str, entry: &mut WorktreeEntry) {
    if let Some(head) = line.strip_prefix("HEAD ") {
        entry.head = head.trim().to_owned();
    } else if let Some(branch) = line.strip_prefix("branch ") {
        let trimmed = branch.trim();
        entry.branch = Some(
            trimmed
                .strip_prefix("refs/heads/")
                .unwrap_or(trimmed)
                .to_owned(),
        );
    } else if line.starts_with("prunable") {
        entry.prunable = true;
    }
}

fn short_sha(head: &str) -> &str {
    head.get(..8).unwrap_or(head)
}

#[cfg(test)]
mod tests;
