// SPDX-License-Identifier: GPL-2.0-only
//! Hardened AST architectural guardrail (`xtask archguard`) for M50 Strangler-Fig migration.

pub(crate) mod ast;
pub(crate) mod ast_checks;
pub(crate) mod ast_helpers;
pub(crate) mod ast_macro;
pub(crate) mod bdd_reachability;
pub(crate) mod dag;
pub(crate) mod facade;
pub(crate) mod ratchets;
pub(crate) mod rules;

use crate::{
    archguard::ast::CrateAstSummary,
    cargo_tree::{Metadata, Package, inventory},
    process::{BuildResult, Runner},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub(crate) fn check(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let workspaces = inventory(root, runner)?;
    check_workspaces(root, &workspaces)
}

pub(crate) fn check_workspaces(root: &Path, workspaces: &[Metadata]) -> BuildResult<()> {
    let root_workspace = workspaces
        .iter()
        .find(|ws| ws.workspace_root == root)
        .or_else(|| workspaces.first())
        .ok_or_else(|| format!("{}: expected at least one Cargo workspace", root.display()))?;
    check_workspace(root, root_workspace, true)
}

pub(crate) fn check_workspace(
    root: &Path,
    workspace: &Metadata,
    enforce_global_ratchets: bool,
) -> BuildResult<()> {
    let allowlist = dag::load_not_applicable(root)?;
    let mut violations = dag::check_dependency_dag(workspace)?;
    let summaries = inspect_members(root, workspace, &allowlist, &mut violations)?;
    if enforce_global_ratchets {
        ratchets::check_global_ratchets(root, workspace, &summaries, &mut violations)?;
    }
    format_result(violations)
}

fn inspect_members(
    root: &Path,
    workspace: &Metadata,
    allowlist: &BTreeSet<dag::NotApplicableEntry>,
    violations: &mut Vec<String>,
) -> BuildResult<BTreeMap<String, CrateAstSummary>> {
    let members: BTreeSet<&str> = workspace
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();
    let mut summaries = BTreeMap::new();
    for pkg in workspace
        .packages
        .iter()
        .filter(|p| members.contains(p.id.as_str()))
    {
        if let Some(summary) = inspect_member(root, pkg, allowlist, violations)? {
            summaries.insert(pkg.name.clone(), summary);
        }
    }
    Ok(summaries)
}

fn inspect_member(
    root: &Path,
    package: &Package,
    allowlist: &BTreeSet<dag::NotApplicableEntry>,
    violations: &mut Vec<String>,
) -> BuildResult<Option<CrateAstSummary>> {
    let Some(rule) = rules::crate_rule(&package.name) else {
        return Ok(None);
    };
    let src_dir = package.manifest_path.parent().unwrap_or(root).join("src");
    let summary = ast::inspect_crate_sources(&package.name, &src_dir, &rule, allowlist)?;
    violations.extend(summary.violations.iter().cloned());
    record_path_escape_violation(&package.name, &rule, &summary, violations);
    ratchets::check_crate_hygiene(package, &rule, &summary, violations)?;
    Ok(Some(summary))
}

fn record_path_escape_violation(
    name: &str,
    rule: &rules::CrateRule,
    summary: &CrateAstSummary,
    violations: &mut Vec<String>,
) {
    if summary.path_escapes.len() > rule.max_path_escapes {
        violations.push(format!(
            "PathEscape {name}: found {} #[path]/include! escapes (limit {}): {}",
            summary.path_escapes.len(),
            rule.max_path_escapes,
            summary.path_escapes.join("; ")
        ));
    }
}

fn format_result(violations: Vec<String>) -> BuildResult<()> {
    if violations.is_empty() {
        return Ok(());
    }
    Err(format!(
        "archguard failed with {} violation(s):\n- {}",
        violations.len(),
        violations.join("\n- ")
    ))
}

#[cfg(test)]
mod tests;
