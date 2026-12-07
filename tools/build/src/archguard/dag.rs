// SPDX-License-Identifier: GPL-2.0-only
//! Fail-closed Cargo DAG checker and 4-tuple `Surface::NotApplicable` allowlist loader.

use crate::{
    archguard::rules::{CrateRule, VALID_SURFACES, crate_rule},
    cargo_tree::{Dependency, Metadata, Package},
    process::BuildResult,
    tree::read_text,
};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub(crate) struct NotApplicableEntry {
    pub(crate) crate_name: String,
    pub(crate) slice: String,
    pub(crate) surface: String,
    pub(crate) reason: String,
}

#[derive(Deserialize)]
struct NotApplicableFile {
    #[serde(default)]
    entries: Vec<NotApplicableEntry>,
}

pub(crate) fn load_not_applicable(root: &Path) -> BuildResult<BTreeSet<NotApplicableEntry>> {
    let path = root.join("architecture/allowed-not-applicable.toml");
    let parsed: NotApplicableFile = toml::from_str(&read_text(&path)?)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let mut set = BTreeSet::new();
    for entry in parsed.entries {
        validate_allowlist_entry(&path, &entry)?;
        insert_unique_entry(&path, entry, &mut set)?;
    }
    Ok(set)
}

fn insert_unique_entry(
    path: &Path,
    entry: NotApplicableEntry,
    set: &mut BTreeSet<NotApplicableEntry>,
) -> BuildResult<()> {
    if set.insert(entry.clone()) {
        return Ok(());
    }
    Err(format!(
        "{}: duplicate 4-tuple ({}, {}, {}, {})",
        path.display(),
        entry.crate_name,
        entry.slice,
        entry.surface,
        entry.reason
    ))
}

fn validate_allowlist_entry(path: &Path, entry: &NotApplicableEntry) -> BuildResult<()> {
    let p = path.display();
    let empty = entry.crate_name.trim().is_empty()
        || entry.slice.trim().is_empty()
        || entry.reason.trim().is_empty();
    if empty {
        return Err(format!("{p}: entry has empty field"));
    }
    if crate_rule(&entry.crate_name).is_none() {
        return Err(format!("{p}: unknown crate_name {:?}", entry.crate_name));
    }
    if !VALID_SURFACES.contains(&entry.surface.as_str()) {
        return Err(format!("{p}: invalid surface {:?}", entry.surface));
    }
    Ok(())
}

pub(crate) fn check_dependency_dag(workspace: &Metadata) -> BuildResult<Vec<String>> {
    let members: BTreeSet<&str> = workspace
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();
    let mut violations = Vec::new();
    let mut edges: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for pkg in workspace
        .packages
        .iter()
        .filter(|pkg| members.contains(pkg.id.as_str()))
    {
        check_member_package(pkg, &mut edges, &mut violations);
    }
    check_acyclic(&edges, &mut violations);
    Ok(violations)
}

fn check_member_package<'a>(
    package: &'a Package,
    edges: &mut BTreeMap<&'a str, BTreeSet<&'a str>>,
    violations: &mut Vec<String>,
) {
    let Some(rule) = crate_rule(&package.name) else {
        violations.push(format!(
            "DAG: workspace crate {:?} is missing from archguard fail-closed allowlist",
            package.name
        ));
        return;
    };
    let entry = edges.entry(package.name.as_str()).or_default();
    for dep in &package.dependencies {
        check_package_dep(package, dep, &rule, violations);
        if dep.kind.is_none() && dep.name.starts_with("oblikovati-") {
            entry.insert(dep.name.as_str());
        }
    }
}

fn check_package_dep(
    pkg: &Package,
    dep: &Dependency,
    rule: &CrateRule,
    violations: &mut Vec<String>,
) {
    let kind = dep.kind.as_deref().unwrap_or("normal");
    if dep.name.starts_with("martensite-") && !rule.allows_martensite {
        violations.push(format!(
            "DAG: {} ({kind}) forbidden kernel {}",
            pkg.name, dep.name
        ));
    }
    if is_forbidden_ui_dep(&dep.name, rule) {
        violations.push(format!(
            "DAG: {} ({kind}) forbidden UI {}",
            pkg.name, dep.name
        ));
    }
    if dep.name.starts_with("oblikovati-") {
        check_internal_dep(pkg, dep, rule, violations);
    }
}

fn is_forbidden_ui_dep(name: &str, rule: &CrateRule) -> bool {
    rule.forbids_imgui && matches!(name, "imgui" | "imgui-sys" | "oblikovati-gui")
}

fn check_internal_dep(
    pkg: &Package,
    dep: &Dependency,
    rule: &CrateRule,
    violations: &mut Vec<String>,
) {
    let Some(allowed) = is_internal_dep_allowed(pkg, dep, rule) else {
        violations.push(format!(
            "DAG: {} bad kind {:?} on {}",
            pkg.name, dep.kind, dep.name
        ));
        return;
    };
    if !allowed {
        let kind = dep.kind.as_deref().unwrap_or("normal");
        violations.push(format!(
            "DAG: {} ({kind}) unauthorized dep {}",
            pkg.name, dep.name
        ));
    }
}

fn is_internal_dep_allowed(pkg: &Package, dep: &Dependency, rule: &CrateRule) -> Option<bool> {
    let name = dep.name.as_str();
    match dep.kind.as_deref() {
        None => Some(rule.normal_deps.contains(&name)),
        Some("dev") => Some(
            name == pkg.name || rule.dev_deps.contains(&name) || rule.normal_deps.contains(&name),
        ),
        Some("build") => Some(rule.build_deps.contains(&name)),
        Some(_) => None,
    }
}

fn check_acyclic<'a>(graph: &BTreeMap<&'a str, BTreeSet<&'a str>>, violations: &mut Vec<String>) {
    let mut state: BTreeMap<&'a str, u8> = BTreeMap::new();
    for &node in graph.keys() {
        if state.get(node).copied().unwrap_or(0) == 0 {
            dfs_cycle(node, graph, &mut state, violations);
        }
    }
}

fn dfs_cycle<'a>(
    node: &'a str,
    graph: &BTreeMap<&'a str, BTreeSet<&'a str>>,
    state: &mut BTreeMap<&'a str, u8>,
    violations: &mut Vec<String>,
) {
    state.insert(node, 1);
    let Some(neighbors) = graph.get(node) else {
        state.insert(node, 2);
        return;
    };
    for &next in neighbors {
        match state.get(next).copied().unwrap_or(0) {
            1 => violations.push(format!("DAG: cycle detected between {node} and {next}")),
            0 if graph.contains_key(next) => dfs_cycle(next, graph, state, violations),
            _ => {}
        }
    }
    state.insert(node, 2);
}
