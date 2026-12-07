// SPDX-License-Identifier: GPL-2.0-only
//! Shared `OBK_BDD_ROOT` and `OBK_BDD_STRICT` resolution for Advanced Surfacing BDD & parity gates
//! (M49 Audit Finding A3 & Gate #1; #4261).
//!
//! When `OBK_BDD_STRICT=1` (or `true`/`yes`), or when `OBK_BDD_ROOT` is explicitly set to a
//! nonexistent path, resolution panics instead of silently skipping.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Default local checkout path for `MCAD-Scenarios`.
pub const DEFAULT_SCENARIOS_ROOT: &str = "/mnt/vininas-projects/MCAD-Scenarios";

/// Return `true` when `OBK_BDD_STRICT` enables fail-closed BDD root resolution.
pub fn is_strict_mode() -> bool {
    parse_strict_flag(std::env::var_os("OBK_BDD_STRICT").as_deref())
}

/// Parse an `OBK_BDD_STRICT` environment value (`"1"`, `"true"`, `"yes"` => `true`).
pub fn parse_strict_flag(raw: Option<&OsStr>) -> bool {
    let Some(value) = raw.and_then(OsStr::to_str) else {
        return false;
    };
    let trimmed = value.trim();
    !trimmed.is_empty()
        && !trimmed.eq_ignore_ascii_case("0")
        && !trimmed.eq_ignore_ascii_case("false")
        && !trimmed.eq_ignore_ascii_case("no")
}

/// Pure resolver for testing and production use.
pub fn resolve_bdd_root_with(
    env_root: Option<&Path>,
    default_root: &Path,
    strict: bool,
) -> Result<Option<PathBuf>, String> {
    if let Some(root) = env_root {
        if root.is_dir() {
            return Ok(Some(root.to_path_buf()));
        }
        return Err(format!(
            "OBK_BDD_ROOT is set, but {} is not an existing directory",
            root.display()
        ));
    }
    if default_root.is_dir() {
        return Ok(Some(default_root.to_path_buf()));
    }
    if strict {
        return Err(format!(
            "OBK_BDD_STRICT=1 is set, but neither OBK_BDD_ROOT nor default {} exists",
            default_root.display()
        ));
    }
    Ok(None)
}

/// Resolve the `MCAD-Scenarios` root directory from `OBK_BDD_ROOT` or the default mount.
/// Panics if `OBK_BDD_ROOT` points to a missing directory or if `OBK_BDD_STRICT=1` and no root exists.
#[cfg(target_os = "linux")]
pub fn resolve_bdd_root() -> Option<PathBuf> {
    let env_root = std::env::var_os("OBK_BDD_ROOT").map(PathBuf::from);
    resolve_bdd_root_with(
        env_root.as_deref(),
        Path::new(DEFAULT_SCENARIOS_ROOT),
        is_strict_mode(),
    )
    .unwrap_or_else(|err| panic!("{err}"))
}

/// Pure feature-file resolver for testing and production use.
pub fn resolve_bdd_feature_with(
    env_root: Option<&Path>,
    default_root: &Path,
    strict: bool,
    rel_path: &str,
) -> Result<Option<PathBuf>, String> {
    let Some(root) = resolve_bdd_root_with(env_root, default_root, strict)? else {
        return Ok(None);
    };
    let candidate = root.join(rel_path);
    if candidate.is_file() {
        return Ok(Some(candidate));
    }
    if strict || env_root.is_some() {
        return Err(format!(
            "BDD file not found at {} (OBK_BDD_STRICT={strict}, OBK_BDD_ROOT_set={})",
            candidate.display(),
            env_root.is_some()
        ));
    }
    Ok(None)
}

/// Resolve a relative `.feature` or `FUNCTIONAL.md` path under the `MCAD-Scenarios` root.
/// Panics when `OBK_BDD_STRICT=1` or `OBK_BDD_ROOT` is set and the file does not exist.
pub fn resolve_bdd_feature(rel_path: &str) -> Option<PathBuf> {
    let env_root = std::env::var_os("OBK_BDD_ROOT").map(PathBuf::from);
    resolve_bdd_feature_with(
        env_root.as_deref(),
        Path::new(DEFAULT_SCENARIOS_ROOT),
        is_strict_mode(),
        rel_path,
    )
    .unwrap_or_else(|err| panic!("{err}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_flag_parsing_handles_truthy_and_falsy_values() {
        assert!(!parse_strict_flag(None));
        assert!(!parse_strict_flag(Some(OsStr::new(""))));
        assert!(!parse_strict_flag(Some(OsStr::new("0"))));
        assert!(!parse_strict_flag(Some(OsStr::new("false"))));
        assert!(!parse_strict_flag(Some(OsStr::new("NO"))));
        assert!(parse_strict_flag(Some(OsStr::new("1"))));
        assert!(parse_strict_flag(Some(OsStr::new("true"))));
        assert!(parse_strict_flag(Some(OsStr::new("yes"))));
    }

    #[test]
    fn strict_mode_fails_when_root_is_missing() {
        let missing = Path::new("/nonexistent/mcad-scenarios-strict-check");
        let err = resolve_bdd_root_with(None, missing, true).unwrap_err();
        assert!(err.contains("OBK_BDD_STRICT=1"), "got: {err}");
        assert_eq!(resolve_bdd_root_with(None, missing, false).unwrap(), None);
    }

    #[test]
    fn explicit_nonexistent_bdd_root_always_fails_even_when_not_strict() {
        let missing = Path::new("/nonexistent/explicit-bdd-root");
        let err = resolve_bdd_root_with(Some(missing), missing, false).unwrap_err();
        assert!(err.contains("OBK_BDD_ROOT is set"), "got: {err}");
    }

    #[test]
    fn strict_mode_fails_when_feature_file_is_missing_under_valid_root() {
        let valid_dir = std::env::temp_dir();
        let err = resolve_bdd_feature_with(
            Some(&valid_dir),
            &valid_dir,
            true,
            "features/advanced-surfacing/does-not-exist.feature",
        )
        .unwrap_err();
        assert!(err.contains("BDD file not found"), "got: {err}");
    }
}
