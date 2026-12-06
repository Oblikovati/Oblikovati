// SPDX-License-Identifier: GPL-2.0-only
//! Post-release build storage reclamation (`cargo xtask release clean`).

use crate::process::{BuildResult, Runner, execute};
use std::{
    fs,
    path::{Path, PathBuf},
};

const CLEAN_DIRS: &[&str] = &["target/xtask", "target/dist", "target", "dist", "stage"];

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
    run_clean(root, runner, dry_run)
}

/// Remove build/distribution artifacts and clean, merged `release-*` worktrees.
pub(crate) fn run_clean(root: &Path, runner: &dyn Runner, dry_run: bool) -> BuildResult<()> {
    for rel in CLEAN_DIRS {
        remove_dir_if_present(&root.join(rel), dry_run)?;
    }
    clean_release_worktrees(root, runner, dry_run)
}

fn remove_dir_if_present(path: &Path, dry_run: bool) -> BuildResult<()> {
    if !path.exists() {
        return Ok(());
    }
    if dry_run {
        println!("[dry-run] would remove {}", path.display());
        return Ok(());
    }
    println!("Removing {}", path.display());
    fs::remove_dir_all(path).map_err(|err| format!("remove {}: {err}", path.display()))
}

fn clean_release_worktrees(root: &Path, runner: &dyn Runner, dry_run: bool) -> BuildResult<()> {
    let wt_root = root.join(".slim/worktrees");
    if !wt_root.is_dir() {
        return Ok(());
    }
    for dir in release_worktree_dirs(&wt_root)? {
        maybe_remove_worktree(root, runner, &dir, dry_run)?;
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
    let status = runner.output(dir, "git", &["status", "--porcelain"])?;
    if !status.trim().is_empty() {
        println!("Skipping dirty release worktree {}", dir.display());
        return Ok(());
    }
    if dry_run {
        println!("[dry-run] would remove release worktree {}", dir.display());
        return Ok(());
    }
    let dir_str = dir.to_string_lossy();
    execute(runner, root, &["git", "worktree", "remove", &dir_str])
}
