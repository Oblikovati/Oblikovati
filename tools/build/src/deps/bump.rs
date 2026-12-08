// SPDX-License-Identifier: GPL-2.0-only
//! Atomic dependency pin bumper (`cargo xtask deps bump <api|martensite> <version> <revision>`).

use crate::{
    impact::{WorkspaceGraph, classify, load_root_metadata},
    process::{BuildResult, Runner, execute},
    release_config,
    tree::{read_text, write_text},
    version::api_field,
};
use std::{collections::BTreeMap, path::Path};

/// Atomically bump `[api]` or `[kernel]` in `release.toml`, root `[workspace.dependencies]`, `Cargo.lock`, and `script-docs`.
pub(crate) fn bump(
    root: &Path,
    runner: &dyn Runner,
    target: &str,
    version: &str,
    revision: &str,
) -> BuildResult<()> {
    validate_bump_args(target, version, revision)?;
    let catalog = resolve_bump_catalog(root, runner, target, version, revision)?;
    update_release_toml(root, target, version, revision)?;
    update_workspace_cargo_toml(root, target, version, revision, &catalog)?;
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

fn resolve_bump_catalog(
    root: &Path,
    runner: &dyn Runner,
    target: &str,
    version: &str,
    revision: &str,
) -> BuildResult<BTreeMap<String, String>> {
    if target != "martensite" {
        return Ok(BTreeMap::new());
    }
    let repo = release_config::load(root)?.kernel.repository;
    let raw = download_kernel_catalog(root, runner, &repo, version)?;
    parse_kernel_catalog(&raw, revision)
}

fn download_kernel_catalog(
    root: &Path,
    runner: &dyn Runner,
    repo: &str,
    ver: &str,
) -> BuildResult<String> {
    let (tag, pat) = (format!("v{ver}"), format!("martensite-{ver}-packages.json"));
    let args = [
        "release",
        "download",
        &tag,
        "--repo",
        repo,
        "--pattern",
        &pat,
        "--output",
        "-",
    ];
    runner.output(root, "gh", &args)
}

fn parse_kernel_catalog(raw: &str, expected_rev: &str) -> BuildResult<BTreeMap<String, String>> {
    let val: serde_json::Value =
        serde_json::from_str(raw).map_err(|err| format!("martensite catalog JSON: {err}"))?;
    let actual_rev = val["source_workspace"]["revision"].as_str();
    if actual_rev != Some(expected_rev) {
        return Err(format!(
            "martensite catalog revision {actual_rev:?}: expected {expected_rev}"
        ));
    }
    extract_catalog_packages(&val)
}

fn extract_catalog_packages(val: &serde_json::Value) -> BuildResult<BTreeMap<String, String>> {
    let packages = val["packages"]
        .as_array()
        .ok_or("martensite catalog: expected `packages` array")?;
    let mut versions = BTreeMap::new();
    for pkg in packages {
        let name = pkg["name"]
            .as_str()
            .ok_or("martensite catalog: missing package name")?;
        let ver = pkg["version"]
            .as_str()
            .ok_or("martensite catalog: missing package version")?;
        versions.insert(name.to_owned(), ver.to_owned());
    }
    Ok(versions)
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
    catalog: &BTreeMap<String, String>,
) -> BuildResult<()> {
    let path = root.join("Cargo.toml");
    let text = read_text(&path)?;
    let rewritten = rewrite_workspace_lines(&text, target, ver, rev, catalog)?;
    write_text(&path, &rewritten)
}

fn rewrite_workspace_lines(
    text: &str,
    target: &str,
    ver: &str,
    rev: &str,
    catalog: &BTreeMap<String, String>,
) -> BuildResult<String> {
    let (mut out, mut hits) = (String::with_capacity(text.len()), 0usize);
    for line in text.lines() {
        let next = rewrite_ws_dep_line(line, target, ver, rev, catalog, &mut hits)?;
        out.push_str(&next);
        out.push('\n');
    }
    if hits > 0 {
        return Ok(out);
    }
    Err(format!(
        "Cargo.toml [workspace.dependencies]: no {target} entries"
    ))
}

fn rewrite_ws_dep_line(
    line: &str,
    target: &str,
    ver: &str,
    rev: &str,
    catalog: &BTreeMap<String, String>,
    hits: &mut usize,
) -> BuildResult<String> {
    let Some(name) = line.trim_start().split_once('=').map(|(k, _)| k.trim()) else {
        return Ok(line.to_owned());
    };
    let Some(pkg_ver) = target_dep_version(target, name, ver, catalog)? else {
        return Ok(line.to_owned());
    };
    *hits += 1;
    Ok(rewrite_rev_and_ver(line, rev, pkg_ver))
}

fn target_dep_version<'a>(
    target: &str,
    name: &str,
    api_ver: &'a str,
    catalog: &'a BTreeMap<String, String>,
) -> BuildResult<Option<&'a str>> {
    if target == "api" && name == "oblikovati-api" {
        return Ok(Some(api_ver));
    }
    if target == "martensite" && name.starts_with("martensite-") {
        let ver = catalog
            .get(name)
            .ok_or_else(|| format!("martensite catalog: missing version for {name}"))?;
        return Ok(Some(ver.as_str()));
    }
    Ok(None)
}

fn rewrite_rev_and_ver(line: &str, rev: &str, ver: &str) -> String {
    let with_rev = replace_quoted_field(line, "rev = \"", rev);
    replace_quoted_field(&with_rev, "version = \"", &format!("={ver}"))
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
