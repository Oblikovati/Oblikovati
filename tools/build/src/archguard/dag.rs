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
    let raw = read_text(&path)?;
    let parsed: NotApplicableFile =
        toml::from_str(&raw).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut set = BTreeSet::new();
    for entry in parsed.entries {
        if entry.crate_name.trim().is_empty()
            || entry.slice.trim().is_empty()
            || entry.reason.trim().is_empty()
        {
            return Err(format!(
                "{}: allowlist entry must specify non-empty crate_name, slice, surface, and reason",
                path.display()
            ));
        }
        if crate_rule(&entry.crate_name).is_none() {
            return Err(format!(
                "{}: unknown crate_name {:?} in allowlist",
                path.display(),
                entry.crate_name
            ));
        }
        if !VALID_SURFACES.contains(&entry.surface.as_str()) {
            return Err(format!(
                "{}: invalid surface {:?}; expected one of {:?}",
                path.display(),
                entry.surface,
                VALID_SURFACES
            ));
        }
        if !set.insert(entry.clone()) {
            return Err(format!(
                "{}: duplicate 4-tuple allowlist entry ({}, {}, {}, {})",
                path.display(),
                entry.crate_name,
                entry.slice,
                entry.surface,
                entry.reason
            ));
        }
    }
    Ok(set)
}

pub(crate) fn check_dependency_dag(workspace: &Metadata) -> BuildResult<Vec<String>> {
    let members: BTreeSet<&str> = workspace
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();
    let mut violations = Vec::new();
    let mut member_edges: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for package in workspace
        .packages
        .iter()
        .filter(|pkg| members.contains(pkg.id.as_str()))
    {
        let Some(rule) = crate_rule(&package.name) else {
            violations.push(format!(
                "DAG: workspace crate {:?} is missing from archguard fail-closed allowlist",
                package.name
            ));
            continue;
        };
        let entry = member_edges.entry(package.name.as_str()).or_default();
        for dep in &package.dependencies {
            check_package_dep(package, dep, &rule, &mut violations);
            if dep.kind.is_none() && dep.name.starts_with("oblikovati-") {
                entry.insert(dep.name.as_str());
            }
        }
    }
    check_acyclic(&member_edges, &mut violations);
    Ok(violations)
}

fn check_package_dep(
    package: &Package,
    dep: &Dependency,
    rule: &CrateRule,
    violations: &mut Vec<String>,
) {
    let kind_label = dep.kind.as_deref().unwrap_or("normal");
    if dep.name.starts_with("martensite-") && !rule.allows_martensite {
        violations.push(format!(
            "DAG: {} ({kind_label}) depends on forbidden kernel crate {}",
            package.name, dep.name
        ));
    }
    if (dep.name == "imgui" || dep.name == "imgui-sys") && rule.forbids_imgui {
        violations.push(format!(
            "DAG: {} ({kind_label}) depends on forbidden UI crate {}",
            package.name, dep.name
        ));
    }
    if !dep.name.starts_with("oblikovati-") {
        return;
    }
    let allowed = match dep.kind.as_deref() {
        None => rule.normal_deps.contains(&dep.name.as_str()),
        Some("dev") => {
            rule.dev_deps.contains(&dep.name.as_str())
                || rule.normal_deps.contains(&dep.name.as_str())
        }
        Some("build") => rule.build_deps.contains(&dep.name.as_str()),
        Some(other) => {
            violations.push(format!(
                "DAG: {} has unsupported dependency kind {other:?} on {}",
                package.name, dep.name
            ));
            return;
        }
    };
    if !allowed {
        violations.push(format!(
            "DAG: {} ({kind_label}) has unauthorized internal dependency on {}",
            package.name, dep.name
        ));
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
    if let Some(neighbors) = graph.get(node) {
        for &next in neighbors {
            match state.get(next).copied().unwrap_or(0) {
                1 => violations.push(format!("DAG: cycle detected between {node} and {next}")),
                0 if graph.contains_key(next) => dfs_cycle(next, graph, state, violations),
                _ => {}
            }
        }
    }
    state.insert(node, 2);
}
