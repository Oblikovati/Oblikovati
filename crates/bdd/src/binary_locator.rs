// SPDX-License-Identifier: GPL-2.0-only
//! Locate or build the compiled `oblikovati` desktop executable for black-box BDD tests.

use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

const EXPLICIT_BIN_ENV_VARS: [&str; 2] = ["OBK_BDD_BIN", "OBK_BDD_DESKTOP_BINARY"];

/// Locate and freshly build (once per test process) the `oblikovati` binary unless
/// `OBK_BDD_BIN` or `OBK_BDD_DESKTOP_BINARY` is set.
///
/// # Example
///
/// ```no_run
/// let binary = oblikovati_bdd::resolve_oblikovati_binary()?;
/// assert!(binary.is_file());
/// # Ok::<(), String>(())
/// ```
pub fn resolve_oblikovati_binary() -> Result<PathBuf, String> {
    if let Some(explicit) = resolve_explicit_binary(|var| std::env::var(var).ok()) {
        return explicit;
    }
    if std::env::var_os("CI").is_some()
        && let Some(existing) = find_built_binary()
    {
        return Ok(existing);
    }
    build_binary_once()?;
    find_built_binary().ok_or_else(|| {
        "oblikovati binary not found after building oblikovati-head --bin oblikovati".into()
    })
}

pub(crate) fn resolve_explicit_binary<F>(lookup: F) -> Option<Result<PathBuf, String>>
where
    F: Fn(&str) -> Option<String>,
{
    for var in EXPLICIT_BIN_ENV_VARS {
        let Some(explicit) = lookup(var) else {
            continue;
        };
        let path = PathBuf::from(&explicit);
        return Some(
            path.is_file()
                .then_some(path)
                .ok_or_else(|| format!("{var} {explicit:?}: expected an existing file")),
        );
    }
    None
}

fn find_built_binary() -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        "oblikovati.exe"
    } else {
        "oblikovati"
    };
    candidate_target_dirs()
        .into_iter()
        .map(|dir| dir.join(exe_name))
        .find(|p| p.is_file())
}

fn candidate_target_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(target) = std::env::var("CARGO_TARGET_DIR") {
        dirs.push(PathBuf::from(target).join("debug"));
    }
    if let Ok(current) = std::env::current_exe()
        && let Some(deps) = current.parent()
    {
        dirs.push(deps.to_path_buf());
        if let Some(profile_dir) = deps.parent() {
            dirs.push(profile_dir.to_path_buf());
        }
    }
    dirs.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/debug"));
    dirs
}

fn build_binary_once() -> Result<(), String> {
    static BUILT: OnceLock<Result<(), String>> = OnceLock::new();
    BUILT.get_or_init(run_cargo_build_head).clone()
}

fn run_cargo_build_head() -> Result<(), String> {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let status = Command::new("cargo")
        .current_dir(&workspace_root)
        .args([
            "build",
            "--locked",
            "-p",
            "oblikovati-head",
            "--bin",
            "oblikovati",
        ])
        .status()
        .map_err(|e| format!("spawn cargo build oblikovati: {e}"))?;
    if status.success() {
        return Ok(());
    }
    Err(format!(
        "cargo build --locked -p oblikovati-head --bin oblikovati failed ({status})"
    ))
}
