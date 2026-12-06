// SPDX-License-Identifier: GPL-2.0-only
//! Single-source `release.toml` <-> `[workspace.dependencies]` <-> member manifests <-> `Cargo.lock` sync.

use crate::{
    dependencies,
    impact::{WorkspaceGraph, classify, load_root_metadata},
    process::{BuildResult, Runner, execute},
    release_config::{self, ReleasedDependency},
    tree::{read_text, write_text},
    version::api_field,
};
use std::{fs, path::Path};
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
    verify_api_ws_entry(deps, api)?;
    verify_kernel_ws_entries(deps, kernel)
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
) -> BuildResult<()> {
    let mut count = 0usize;
    for (name, val) in deps.iter().filter(|(k, _)| k.starts_with("martensite-")) {
        let entry = val
            .as_table()
            .ok_or_else(|| format!("Cargo.toml [workspace.dependencies] {name}: expected table"))?;
        check_git_and_rev(name, entry, &kernel.repository, &kernel.revision)?;
        count += 1;
    }
    if count == 0 {
        return Err("Cargo.toml [workspace.dependencies]: expected martensite-* entries".into());
    }
    Ok(())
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

/// Atomically bump `[api]` or `[kernel]` in `release.toml`, root `[workspace.dependencies]`, `Cargo.lock`, and `script-docs`.
pub(crate) fn bump(
    root: &Path,
    runner: &dyn Runner,
    target: &str,
    version: &str,
    revision: &str,
) -> BuildResult<()> {
    validate_bump_args(target, version, revision)?;
    update_release_toml(root, target, version, revision)?;
    update_workspace_cargo_toml(root, target, version, revision)?;
    let update_args: &[&str] = if target == "api" {
        &["cargo", "update", "-p", "oblikovati-api"]
    } else {
        &["cargo", "update", "--workspace"]
    };
    execute(runner, root, update_args)?;
    execute(runner, root, &["cargo", "xtask", "script-docs"])?;
    print_affected_summary(root, runner, target)
}

fn validate_bump_args(target: &str, version: &str, revision: &str) -> BuildResult<()> {
    if !matches!(target, "api" | "martensite") {
        return Err(format!(
            "deps bump target {target:?}: expected `api` or `martensite`"
        ));
    }
    api_field(version)?;
    if !release_config::hex_digest(revision, 40) {
        return Err(format!(
            "deps bump revision {revision:?}: expected a 40-digit lowercase hex SHA"
        ));
    }
    Ok(())
}

pub(crate) fn update_release_toml(
    root: &Path,
    target: &str,
    version: &str,
    revision: &str,
) -> BuildResult<()> {
    let section = if target == "api" { "[api]" } else { "[kernel]" };
    let path = root.join("release.toml");
    let text = read_text(&path)?;
    let updated = rewrite_release_section(&text, section, version, revision)?;
    write_text(&path, &updated)
}

fn rewrite_release_section(text: &str, section: &str, ver: &str, rev: &str) -> BuildResult<String> {
    let (mut in_sec, mut hits) = (false, (false, false));
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        in_sec = next_section_state(line, section, in_sec);
        out.push_str(&rewrite_pin_line(line, in_sec, ver, rev, &mut hits));
        out.push('\n');
    }
    if hits == (true, true) {
        return Ok(out);
    }
    Err(format!(
        "release.toml {section}: expected both `version` and `revision` fields"
    ))
}

fn next_section_state(line: &str, target_section: &str, current: bool) -> bool {
    let trimmed = line.trim();
    if trimmed.starts_with('[') && trimmed.ends_with(']') {
        trimmed == target_section
    } else {
        current
    }
}

fn rewrite_pin_line(
    line: &str,
    in_sec: bool,
    version: &str,
    revision: &str,
    hits: &mut (bool, bool),
) -> String {
    let trimmed = line.trim_start();
    if in_sec && trimmed.starts_with("version =") {
        hits.0 = true;
        return format!("version = \"{version}\"");
    }
    if in_sec && trimmed.starts_with("revision =") {
        hits.1 = true;
        return format!("revision = \"{revision}\"");
    }
    line.to_owned()
}

pub(crate) fn update_workspace_cargo_toml(
    root: &Path,
    target: &str,
    ver: &str,
    rev: &str,
) -> BuildResult<()> {
    let path = root.join("Cargo.toml");
    let text = read_text(&path)?;
    let (mut updated, mut hits) = (String::with_capacity(text.len()), 0usize);
    for line in text.lines() {
        updated.push_str(&rewrite_ws_dep_line(line, target, ver, rev, &mut hits));
        updated.push('\n');
    }
    if hits == 0 {
        return Err(format!(
            "Cargo.toml [workspace.dependencies]: no {target} entries"
        ));
    }
    write_text(&path, &updated)
}

fn rewrite_ws_dep_line(line: &str, target: &str, ver: &str, rev: &str, hits: &mut usize) -> String {
    let t = line.trim_start();
    let is_api = target == "api" && t.starts_with("oblikovati-api =");
    let is_k = target == "martensite" && t.starts_with("martensite-");
    if !is_api && !is_k {
        return line.to_owned();
    }
    *hits += 1;
    let with_rev = replace_quoted_field(line, "rev = \"", rev);
    if is_api {
        return replace_quoted_field(&with_rev, "version = \"", &format!("={ver}"));
    }
    with_rev
}

fn replace_quoted_field(line: &str, marker: &str, value: &str) -> String {
    let Some(start) = line.find(marker) else {
        return line.to_owned();
    };
    let val_start = start + marker.len();
    let Some(rel_end) = line[val_start..].find('"') else {
        return line.to_owned();
    };
    format!(
        "{}{value}{}",
        &line[..val_start],
        &line[val_start + rel_end..]
    )
}

fn print_affected_summary(root: &Path, runner: &dyn Runner, target: &str) -> BuildResult<()> {
    let metadata = load_root_metadata(root, runner)?;
    let graph = WorkspaceGraph::from_metadata(root, &metadata)?;
    let changed = vec![
        "release.toml".into(),
        "Cargo.toml".into(),
        "Cargo.lock".into(),
    ];
    let affected = classify(&graph, "deps-bump", &changed).all_crates();
    println!(
        "Bumped {target} pin; affected workspace crates ({}): {}",
        affected.len(),
        affected.join(", ")
    );
    Ok(())
}
