// SPDX-License-Identifier: GPL-2.0-only
//! Post-release build storage reclamation (`cargo xtask release clean`).

use crate::process::{BuildResult, Runner, execute};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Parse CLI args and reclaim post-release build storage (`target/`, `dist/`, `stage/`, merged release worktrees).
pub(crate) fn run_clean_cli(root: &Path, runner: &dyn Runner, rest: &[&str]) -> BuildResult<()> {
    let dry_run = match rest {
        [] => false,
        ["--dry-run"] => true,
        _ => {
            return Err(format!(
                "release clean {rest:?}: expected optional --dry-run"
            ));
        }
    };
    let exe = std::env::current_exe().ok();
    run_clean_with_exe(root, runner, dry_run, exe.as_deref())
}

/// Remove build/distribution artifacts (preserving active `target/xtask`) and clean, merged `release-*` worktrees.
pub(crate) fn run_clean_with_exe(
    root: &Path,
    runner: &dyn Runner,
    dry_run: bool,
    current_exe: Option<&Path>,
) -> BuildResult<()> {
    clean_target_dir(root, dry_run, current_exe)?;
    for rel in ["dist", "stage"] {
        remove_path_if_present(&root.join(rel), dry_run)?;
    }
    clean_release_worktrees(root, runner, dry_run)
}

fn clean_target_dir(root: &Path, dry_run: bool, current_exe: Option<&Path>) -> BuildResult<()> {
    let target = root.join("target");
    if !target.exists() {
        return Ok(());
    }
    let preserve_xtask =
        cfg!(windows) || current_exe.is_some_and(|exe| exe.starts_with(target.join("xtask")));
    if !preserve_xtask {
        return remove_path_if_present(&target, dry_run);
    }
    clean_target_siblings(&target, dry_run)
}

fn clean_target_siblings(target: &Path, dry_run: bool) -> BuildResult<()> {
    for entry in fs::read_dir(target).map_err(|e| format!("read {}: {e}", target.display()))? {
        let path = entry.map_err(|e| format!("read target entry: {e}"))?.path();
        if path.file_name().is_some_and(|name| name == "xtask") {
            println!("Preserving active {}", path.display());
            continue;
        }
        remove_path_if_present(&path, dry_run)?;
    }
    Ok(())
}

fn remove_path_if_present(path: &Path, dry_run: bool) -> BuildResult<()> {
    if !path.exists() {
        return Ok(());
    }
    if dry_run {
        println!("[dry-run] would remove {}", path.display());
        return Ok(());
    }
    println!("Removing {}", path.display());
    if path.is_dir() {
        fs::remove_dir_all(path).map_err(|err| format!("remove {}: {err}", path.display()))
    } else {
        fs::remove_file(path).map_err(|err| format!("remove {}: {err}", path.display()))
    }
}

fn clean_release_worktrees(root: &Path, runner: &dyn Runner, dry_run: bool) -> BuildResult<()> {
    let wt_root = root.join(".slim/worktrees");
    if wt_root.is_dir() {
        for dir in release_worktree_dirs(&wt_root)? {
            maybe_remove_worktree(root, runner, &dir, dry_run)?;
        }
    }
    if !dry_run {
        execute(runner, root, &["git", "worktree", "prune"])?;
    }
    Ok(())
}

fn release_worktree_dirs(wt_root: &Path) -> BuildResult<Vec<PathBuf>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(wt_root).map_err(|e| format!("read {}: {e}", wt_root.display()))? {
        let path = entry.map_err(|e| format!("read entry: {e}"))?.path();
        let is_rel = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("release-"));
        if path.is_dir() && is_rel {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

fn maybe_remove_worktree(
    root: &Path,
    runner: &dyn Runner,
    dir: &Path,
    dry_run: bool,
) -> BuildResult<()> {
    if !is_clean_worktree(runner, dir)? || !is_worktree_merged(root, runner, dir) {
        println!(
            "Skipping active/unmerged release worktree {}",
            dir.display()
        );
        return Ok(());
    }
    if dry_run {
        println!("[dry-run] would remove release worktree {}", dir.display());
        return Ok(());
    }
    let dir_str = dir.to_string_lossy();
    execute(runner, root, &["git", "worktree", "remove", &dir_str])
}

fn is_clean_worktree(runner: &dyn Runner, dir: &Path) -> BuildResult<bool> {
    let status = runner.output(dir, "git", &["status", "--porcelain"])?;
    Ok(status.trim().is_empty())
}

fn is_worktree_merged(root: &Path, runner: &dyn Runner, dir: &Path) -> bool {
    let Ok(head) = runner.output(dir, "git", &["rev-parse", "HEAD"]) else {
        return false;
    };
    let sha = head.trim();
    if sha.is_empty() {
        return false;
    }
    ["origin/rust", "origin/rust-work"].iter().any(|branch| {
        runner
            .output(root, "git", &["merge-base", "--is-ancestor", sha, branch])
            .is_ok()
    })
}
