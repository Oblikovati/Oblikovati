// SPDX-License-Identifier: GPL-2.0-only
//! Hardened AST architectural guardrail (`xtask archguard`) for M50 Strangler-Fig migration.

pub(crate) mod ast;
pub(crate) mod ast_helpers;
pub(crate) mod dag;
pub(crate) mod facade;
pub(crate) mod ratchets;
pub(crate) mod rules;

use crate::{
    cargo_tree::{Metadata, inventory},
    process::{BuildResult, Runner},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub(crate) fn check(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let workspaces = inventory(root, runner)?;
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
    let members: BTreeSet<&str> = workspace
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();
    let mut summaries = BTreeMap::new();

    for package in workspace
        .packages
        .iter()
        .filter(|pkg| members.contains(pkg.id.as_str()))
    {
        let Some(rule) = rules::crate_rule(&package.name) else {
            continue;
        };
        let pkg_dir = package.manifest_path.parent().unwrap_or(root);
        let src_dir = pkg_dir.join("src");
        let summary = ast::inspect_crate_sources(&package.name, &src_dir, &rule, &allowlist)?;
        violations.extend(summary.violations.iter().cloned());
        if summary.path_escapes.len() > rule.max_path_escapes {
            violations.push(format!(
                "PathEscape {}: found {} #[path]/include! escapes from src/ (ratchet limit is {}): {}",
                package.name,
                summary.path_escapes.len(),
                rule.max_path_escapes,
                summary.path_escapes.join("; ")
            ));
        }
        ratchets::check_crate_hygiene(package, &rule, &summary, &mut violations)?;
        summaries.insert(package.name.clone(), summary);
    }

    if enforce_global_ratchets {
        ratchets::check_global_ratchets(root, workspace, &summaries, &mut violations)?;
    }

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
