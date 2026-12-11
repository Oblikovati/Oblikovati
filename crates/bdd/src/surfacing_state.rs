// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Class-A Advanced Surfacing state and strict `OBK_BDD_ROOT` / `OBK_BDD_STRICT`
//! feature-root resolution for Wave 4 (`#4304`).

use std::{
    collections::BTreeMap,
    ffi::OsStr,
    path::{Path, PathBuf},
};

/// Default local checkout path for `MCAD-Scenarios`.
pub const DEFAULT_SCENARIOS_ROOT: &str = "/mnt/vininas-projects/MCAD-Scenarios";

/// Advanced surfacing workflow state tracked across black-box BDD scenarios.
#[derive(Clone, Debug, Default)]
pub struct SurfacingBddState {
    pub active_tool: Option<String>,
    pub surface_features: Vec<String>,
    pub curve_features: Vec<String>,
    pub parameters: BTreeMap<String, String>,
    pub active_collection: Option<String>,
    pub symmetry_enabled: bool,
    pub diagnostic_mode: Option<String>,
    pub last_status: String,
}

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

/// Pure resolver for `MCAD-Scenarios` root directory with strict fail-closed semantics.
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

/// Pure feature-file resolver for `MCAD-Scenarios` relative paths.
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

/// Resolve a relative `.feature` path under `OBK_BDD_ROOT` or `DEFAULT_SCENARIOS_ROOT`.
pub fn resolve_bdd_feature(rel_path: &str) -> Result<Option<PathBuf>, String> {
    let env_root = std::env::var_os("OBK_BDD_ROOT").map(PathBuf::from);
    resolve_bdd_feature_with(
        env_root.as_deref(),
        Path::new(DEFAULT_SCENARIOS_ROOT),
        is_strict_mode(),
        rel_path,
    )
}
