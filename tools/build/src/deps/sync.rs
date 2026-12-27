// SPDX-License-Identifier: GPL-2.0-only
//! Single-source `release.toml` <-> `[workspace.dependencies]` <-> member manifests <-> `Cargo.lock` verification.

use crate::{
    dependencies,
    process::BuildResult,
    release_config::{self, ReleasedDependency},
    tree::read_text,
};
use std::{collections::BTreeMap, fs, path::Path};
use toml::Value;

/// Returns `true` for Oblikovati-owned upstream dependencies managed via `[workspace.dependencies]`.
pub(crate) fn is_managed_owner_dep(name: &str) -> bool {
    name == "oblikovati-api" || name.starts_with("martensite-")
}

/// Verify `release.toml`, root `[workspace.dependencies]`, member `Cargo.toml`s, and `Cargo.lock` agree.
pub(crate) fn check_workspace_pins(root: &Path) -> BuildResult<()> {
    let config = release_config::load(root)?;
    release_config::validate_pin(&config.api)?;
    release_config::validate_pin(&config.kernel)?;
    check_root_workspace_deps(root, &config.api, &config.kernel)?;
    check_all_member_manifests(root)?;
    dependencies::check_pins(root)
}

/// Verify a single member manifest inherits `oblikovati-api` / `martensite-*` via `workspace = true`.
pub(crate) fn check_member_manifest_inheritance(
    manifest_path: &Path,
    crate_name: &str,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    let text = read_text(manifest_path)?;
    let parsed: Value = toml::from_str(&text)
        .map_err(|err| format!("{}: invalid Cargo.toml: {err}", manifest_path.display()))?;
    inspect_dep_tables(&parsed, crate_name, violations);
    inspect_target_tables(&parsed, crate_name, violations);
    Ok(())
}

fn inspect_dep_tables(table: &Value, crate_name: &str, violations: &mut Vec<String>) {
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        if let Some(deps) = table.get(section).and_then(Value::as_table) {
            check_table_entries(deps, crate_name, section, violations);
        }
    }
}

fn inspect_target_tables(root_toml: &Value, crate_name: &str, violations: &mut Vec<String>) {
    let Some(targets) = root_toml.get("target").and_then(Value::as_table) else {
        return;
    };
    for target_tbl in targets.values() {
        inspect_dep_tables(target_tbl, crate_name, violations);
    }
}

fn check_table_entries(
    deps: &toml::map::Map<String, Value>,
    crate_name: &str,
    section: &str,
    violations: &mut Vec<String>,
) {
    for (dep, value) in deps {
        if is_managed_owner_dep(dep) && !inherits_workspace_only(value) {
            violations.push(format!(
                "WorkspacePin {crate_name} [{section}] `{dep}`: must use `{dep}.workspace = true` without inline git/rev/version"
            ));
        }
    }
}

fn inherits_workspace_only(value: &Value) -> bool {
    let Some(tbl) = value.as_table() else {
        return false;
    };
    let inherited = tbl.get("workspace").and_then(Value::as_bool) == Some(true);
    let has_inline =
        tbl.contains_key("git") || tbl.contains_key("rev") || tbl.contains_key("version");
    inherited && !has_inline
}

fn check_root_workspace_deps(
    root: &Path,
    api: &ReleasedDependency,
    kernel: &ReleasedDependency,
) -> BuildResult<()> {
    let manifest_path = root.join("Cargo.toml");
    let parsed: Value = toml::from_str(&read_text(&manifest_path)?)
        .map_err(|err| format!("{}: {err}", manifest_path.display()))?;
    let deps = parsed
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
        .and_then(Value::as_table)
        .ok_or("Cargo.toml: expected [workspace.dependencies] for API and Martensite pins")?;
    let locked = locked_kernel_versions(&root.join("Cargo.lock"))?;
    verify_api_ws_entry(deps, api)?;
    verify_kernel_ws_entries(deps, kernel, &locked)
}

fn verify_api_ws_entry(
    deps: &toml::map::Map<String, Value>,
    api: &ReleasedDependency,
) -> BuildResult<()> {
    let entry = deps
        .get("oblikovati-api")
        .and_then(Value::as_table)
        .ok_or("Cargo.toml [workspace.dependencies]: missing `oblikovati-api`")?;
    let expected_ver = format!("={}", api.version);
    check_git_and_rev("oblikovati-api", entry, &api.repository, &api.revision)?;
    let actual_ver = entry.get("version").and_then(Value::as_str);
    if actual_ver != Some(expected_ver.as_str()) {
        return Err(format!(
            "Cargo.toml [workspace.dependencies] oblikovati-api version {actual_ver:?}: expected {expected_ver:?}"
        ));
    }
    Ok(())
}

fn verify_kernel_ws_entries(
    deps: &toml::map::Map<String, Value>,
    kernel: &ReleasedDependency,
    locked: &BTreeMap<String, String>,
) -> BuildResult<()> {
    let mut count = 0usize;
    for (name, val) in deps.iter().filter(|(k, _)| k.starts_with("martensite-")) {
        verify_single_kernel_entry(name, val, kernel, locked)?;
        count += 1;
    }
    if count == 0 {
        return Err("Cargo.toml [workspace.dependencies]: expected martensite-* entries".into());
    }
    Ok(())
}

fn verify_single_kernel_entry(
    name: &str,
    val: &Value,
    kernel: &ReleasedDependency,
    locked: &BTreeMap<String, String>,
) -> BuildResult<()> {
    let entry = val
        .as_table()
        .ok_or_else(|| format!("Cargo.toml [workspace.dependencies] {name}: expected table"))?;
    check_git_and_rev(name, entry, &kernel.repository, &kernel.revision)?;
    let ver = locked
        .get(name)
        .ok_or_else(|| format!("Cargo.lock: missing {name}"))?;
    check_entry_version(name, entry, &format!("={ver}"))
}

fn check_entry_version(
    name: &str,
    entry: &toml::map::Map<String, Value>,
    expected: &str,
) -> BuildResult<()> {
    if entry.get("version").and_then(Value::as_str) != Some(expected) {
        return Err(format!(
            "Cargo.toml [workspace.dependencies] {name}: expected {expected:?}"
        ));
    }
    Ok(())
}

fn locked_kernel_versions(lock_path: &Path) -> BuildResult<BTreeMap<String, String>> {
    let parsed: Value = toml::from_str(&read_text(lock_path)?)
        .map_err(|err| format!("{}: {err}", lock_path.display()))?;
    let mut versions = BTreeMap::new();
    let Some(pkgs) = parsed.get("package").and_then(Value::as_array) else {
        return Ok(versions);
    };
    for pkg in pkgs {
        record_kernel_lock_version(pkg, &mut versions);
    }
    Ok(versions)
}

fn record_kernel_lock_version(pkg: &Value, versions: &mut BTreeMap<String, String>) {
    let name = pkg.get("name").and_then(Value::as_str);
    let ver = pkg.get("version").and_then(Value::as_str);
    if let (Some(n), Some(v)) = (name, ver)
        && n.starts_with("martensite-")
    {
        versions.insert(n.to_owned(), v.to_owned());
    }
}

fn check_git_and_rev(
    name: &str,
    entry: &toml::map::Map<String, Value>,
    repo: &str,
    expected_rev: &str,
) -> BuildResult<()> {
    let expected_git = format!("https://github.com/{repo}");
    let actual_git = entry
        .get("git")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim_end_matches(".git");
    let actual_rev = entry.get("rev").and_then(Value::as_str);
    if actual_git != expected_git || actual_rev != Some(expected_rev) {
        return Err(format!(
            "Cargo.toml [workspace.dependencies] {name}: git={actual_git:?} rev={actual_rev:?}, expected {expected_git} @ {expected_rev}"
        ));
    }
    Ok(())
}

fn check_all_member_manifests(root: &Path) -> BuildResult<()> {
    let crates_dir = root.join("crates");
    if !crates_dir.is_dir() {
        return Ok(());
    }
    let mut violations = Vec::new();
    for entry in fs::read_dir(&crates_dir).map_err(|e| format!("read crates/: {e}"))? {
        let dir = entry
            .map_err(|e| format!("read crates/ entry: {e}"))?
            .path();
        check_member_dir(&dir, &mut violations)?;
    }
    if violations.is_empty() {
        return Ok(());
    }
    Err(format!(
        "pin inheritance violation(s):\n- {}",
        violations.join("\n- ")
    ))
}

fn check_member_dir(dir: &Path, violations: &mut Vec<String>) -> BuildResult<()> {
    let manifest = dir.join("Cargo.toml");
    if !manifest.is_file() {
        return Ok(());
    }
    let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("crate");
    check_member_manifest_inheritance(&manifest, name, violations)
}
