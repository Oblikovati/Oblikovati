// SPDX-License-Identifier: GPL-2.0-only
//! Self-hosted `.tools` `PATH` and `kache` compiler-cache environment resolution.

use crate::process::BuildResult;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

const CACHE_MODE_KACHE: &str = "kache";
const CACHE_MODE_OFF: &str = "off";

/// Build the full child-process environment for `root` with caller overrides on top.
pub(crate) fn command_env(
    root: &Path,
    overrides: &[(&str, &str)],
) -> BuildResult<Vec<(String, String)>> {
    let abs_root = canonical_root(root);
    let common_dir = git_common_dir(&abs_root);
    resolve_env(
        &abs_root,
        common_dir.as_deref(),
        &|key| std::env::var(key).ok(),
        overrides,
    )
}

/// Pure environment resolver matching `Makefile` `.tools` `PATH` and `BUILD_CACHE` rules.
pub(crate) fn resolve_env(
    root: &Path,
    git_common: Option<&Path>,
    existing: &dyn Fn(&str) -> Option<String>,
    overrides: &[(&str, &str)],
) -> BuildResult<Vec<(String, String)>> {
    let mut env_vars = Vec::new();
    let home = existing("HOME");
    let path = prepended_path(
        root,
        git_common,
        home.as_deref(),
        existing("PATH").as_deref(),
    );
    env_vars.push(("PATH".into(), path));
    apply_worktree_target_dir(root, git_common, &mut env_vars);
    apply_cache_env(root, git_common, existing, &mut env_vars)?;
    merge_overrides(&mut env_vars, overrides);
    Ok(env_vars)
}

fn linked_main_root<'a>(root: &Path, git_common: Option<&'a Path>) -> Option<&'a Path> {
    git_common
        .and_then(Path::parent)
        .filter(|main| *main != root)
}

fn apply_worktree_target_dir(
    root: &Path,
    git_common: Option<&Path>,
    out: &mut Vec<(String, String)>,
) {
    if linked_main_root(root, git_common).is_some() {
        out.push((
            "CARGO_TARGET_DIR".into(),
            root.join("target").to_string_lossy().into_owned(),
        ));
    }
}

/// Resolve bare executable names against `.tools` first so child `PATH` is always respected.
pub(crate) fn resolve_program(program: &str, env_vars: &[(String, String)]) -> String {
    if program.contains('/') || program.contains('\\') {
        return program.to_owned();
    }
    let Some((_, path_value)) = env_vars.iter().find(|(key, _)| key == "PATH") else {
        return program.to_owned();
    };
    find_on_path(program, path_value)
        .map(|found| found.to_string_lossy().into_owned())
        .unwrap_or_else(|| program.to_owned())
}

/// Search `path_value` for an executable matching `program`.
pub(crate) fn find_on_path(program: &str, path_value: &str) -> Option<PathBuf> {
    for directory in std::env::split_paths(path_value) {
        if let Some(found) = executable_in_dir(&directory, program) {
            return Some(found);
        }
    }
    None
}

/// Return the shared `kache` store directory backed by Git's common directory when available.
pub(crate) fn shared_kache_dir(root: &Path, git_common: Option<&Path>) -> PathBuf {
    match git_common {
        Some(common) => common.join("oblikovati-kache"),
        None => root.join(".cache/kache"),
    }
}

/// Query Git's absolute common directory directly without recursing through `SystemRunner`.
pub(crate) fn git_common_dir(root: &Path) -> Option<PathBuf> {
    let output = Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .current_dir(root)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let raw = String::from_utf8(output.stdout).ok()?;
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| PathBuf::from(trimmed))
}

fn canonical_root(root: &Path) -> PathBuf {
    if root.is_absolute() {
        return root.to_path_buf();
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(root))
        .unwrap_or_else(|_| root.to_path_buf())
}

fn prepended_path(
    root: &Path,
    git_common: Option<&Path>,
    home: Option<&str>,
    current: Option<&str>,
) -> String {
    let mut entries = vec![root.join(".tools")];
    if let Some(common_tools) = git_common.and_then(Path::parent).map(|p| p.join(".tools"))
        && !entries.contains(&common_tools)
    {
        entries.push(common_tools);
    }
    if let Some(home_dir) = home.filter(|value| !value.is_empty()) {
        entries.push(PathBuf::from(home_dir).join(".cargo/bin"));
    }
    append_existing_paths(&mut entries, current);
    std::env::join_paths(&entries)
        .map(|joined| joined.to_string_lossy().into_owned())
        .unwrap_or_else(|_| current.unwrap_or_default().to_owned())
}

fn append_existing_paths(entries: &mut Vec<PathBuf>, current: Option<&str>) {
    if let Some(existing_path) = current {
        for segment in std::env::split_paths(existing_path) {
            if !entries.contains(&segment) {
                entries.push(segment);
            }
        }
    }
}

fn apply_cache_env(
    root: &Path,
    git_common: Option<&Path>,
    existing: &dyn Fn(&str) -> Option<String>,
    out: &mut Vec<(String, String)>,
) -> BuildResult<()> {
    let mode = existing("BUILD_CACHE").unwrap_or_else(|| CACHE_MODE_KACHE.into());
    match mode.as_str() {
        CACHE_MODE_OFF => {
            out.push(("RUSTC_WRAPPER".into(), String::new()));
            Ok(())
        }
        CACHE_MODE_KACHE => {
            apply_kache_defaults(root, git_common, existing, out);
            Ok(())
        }
        other => Err(format!("BUILD_CACHE={other}: expected kache or off")),
    }
}

fn apply_kache_defaults(
    root: &Path,
    git_common: Option<&Path>,
    existing: &dyn Fn(&str) -> Option<String>,
    out: &mut Vec<(String, String)>,
) {
    let wrapper = existing("RUSTC_WRAPPER").unwrap_or_else(|| "kache".into());
    let config = existing("KACHE_CONFIG").unwrap_or_else(|| resolve_kache_config(root, git_common));
    let cache_dir = existing("KACHE_CACHE_DIR").unwrap_or_else(|| {
        shared_kache_dir(root, git_common)
            .to_string_lossy()
            .into_owned()
    });
    out.push(("RUSTC_WRAPPER".into(), wrapper));
    out.push(("KACHE_CONFIG".into(), config));
    out.push(("KACHE_CACHE_DIR".into(), cache_dir));
}

fn resolve_kache_config(root: &Path, git_common: Option<&Path>) -> String {
    let local = root.join(".kache.toml");
    if local.is_file() {
        return local.to_string_lossy().into_owned();
    }
    linked_main_root(root, git_common)
        .map(|main| main.join(".kache.toml"))
        .unwrap_or(local)
        .to_string_lossy()
        .into_owned()
}

fn merge_overrides(base: &mut Vec<(String, String)>, overrides: &[(&str, &str)]) {
    for &(key, value) in overrides {
        if let Some((_, slot)) = base
            .iter_mut()
            .find(|(existing_key, _)| existing_key == key)
        {
            *slot = value.to_owned();
        } else {
            base.push((key.to_owned(), value.to_owned()));
        }
    }
}

fn executable_in_dir(directory: &Path, program: &str) -> Option<PathBuf> {
    let direct = directory.join(program);
    if direct.is_file() {
        return Some(direct);
    }
    if cfg!(windows) && !program.ends_with(".exe") {
        let with_exe = directory.join(format!("{program}.exe"));
        if with_exe.is_file() {
            return Some(with_exe);
        }
    }
    None
}

#[cfg(test)]
mod tests;
