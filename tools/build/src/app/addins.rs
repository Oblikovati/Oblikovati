// SPDX-License-Identifier: GPL-2.0-only
//! Fail-closed add-in library discovery for `cargo xtask app --mcp-bridge`.

use crate::process::BuildResult;
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

/// Resolve a directory containing at least one add-in shared library (`.so`/`.dll`/`.dylib`).
pub(crate) fn resolve_mcp_addins_dir(
    target_dir: &Path,
    main_repo_root: &Path,
    explicit: Option<&str>,
    env_get: &dyn Fn(&str) -> Option<String>,
) -> BuildResult<PathBuf> {
    let candidates = collect_candidates(target_dir, main_repo_root, explicit, env_get);
    if let Some(found) = candidates.iter().find(|dir| has_shared_library(dir)) {
        return Ok(found.clone());
    }
    let searched = candidates
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Err(format!(
        "app --mcp-bridge: no add-in shared library (.so/.dll/.dylib) found; searched: {searched}"
    ))
}

fn collect_candidates(
    target_dir: &Path,
    main_repo_root: &Path,
    explicit: Option<&str>,
    env_get: &dyn Fn(&str) -> Option<String>,
) -> Vec<PathBuf> {
    if let Some(dir) = explicit.filter(|d| !d.is_empty()) {
        return vec![PathBuf::from(dir)];
    }
    let mut out = Vec::new();
    if let Some(dir) = env_get("OBK_ADDINS_DIR").filter(|d| !d.is_empty()) {
        push_unique(&mut out, PathBuf::from(dir));
    }
    push_unique(&mut out, target_dir.join("debug/addins"));
    push_unique(&mut out, main_repo_root.join("target/debug/addins"));
    if let Some(parent) = main_repo_root.parent() {
        push_unique(&mut out, parent.join("Oblikovati.AddIns.MCPBridge/build"));
    }
    out
}

fn push_unique(out: &mut Vec<PathBuf>, path: PathBuf) {
    if !out.contains(&path) {
        out.push(path);
    }
}

fn has_shared_library(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries
        .flatten()
        .any(|entry| is_shared_library_file(&entry.path()))
}

fn is_shared_library_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    path.extension().and_then(OsStr::to_str).is_some_and(|ext| {
        ["so", "dll", "dylib"]
            .iter()
            .any(|cand| ext.eq_ignore_ascii_case(cand))
    })
}
