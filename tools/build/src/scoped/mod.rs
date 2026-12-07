// SPDX-License-Identifier: GPL-2.0-only
//! Crate-scoped and `--affected` inner-loop developer commands (`check|build|test|lint|cov|dup|verify`).

mod args;
#[cfg(test)]
mod args_tests;
mod commands;
#[cfg(test)]
mod tests;

use crate::{
    cargo_tree::Metadata,
    docs,
    impact::{self, WorkspaceGraph},
    process::{BuildResult, Runner},
};
use args::{ScopeTarget, ScopedOptions};
use std::path::Path;

#[derive(Debug, Clone)]
pub(super) struct ResolvedCrate {
    pub(super) name: String,
    pub(super) rel_dir: String,
    pub(super) requires_display: bool,
}

enum TargetSelection {
    DocsOnly,
    Empty,
    Crates(Vec<ResolvedCrate>),
}

/// Dispatch a crate-scoped or `--affected` command.
pub(crate) fn run(
    root: &Path,
    runner: &dyn Runner,
    command: &str,
    raw: &[&str],
) -> BuildResult<()> {
    let options = args::parse(command, raw)?;
    let metadata = impact::load_root_metadata(root, runner)?;
    let graph = WorkspaceGraph::from_metadata(root, &metadata)?;
    let selection = resolve_selection(root, runner, &graph, &options.target)?;
    dispatch_selection(root, runner, command, &options, &metadata, selection)
}

fn resolve_selection(
    root: &Path,
    runner: &dyn Runner,
    graph: &WorkspaceGraph,
    target: &ScopeTarget,
) -> BuildResult<TargetSelection> {
    match target {
        ScopeTarget::Packages(names) => resolve_crate_list(graph, names),
        ScopeTarget::Affected { base } => resolve_affected(root, runner, graph, base.as_deref()),
    }
}

fn resolve_affected(
    root: &Path,
    runner: &dyn Runner,
    graph: &WorkspaceGraph,
    base: Option<&str>,
) -> BuildResult<TargetSelection> {
    let (base_ref, files) = impact::collect_changed_files(root, runner, base)?;
    let report = impact::classify(graph, &base_ref, &files);
    if report.docs_only {
        return Ok(TargetSelection::DocsOnly);
    }
    let names: Vec<String> = report
        .all_crates()
        .into_iter()
        .filter(|name| !crate::coverage::is_bdd_package(name))
        .collect();
    resolve_crate_list(graph, &names)
}

fn resolve_crate_list(graph: &WorkspaceGraph, names: &[String]) -> BuildResult<TargetSelection> {
    if names.is_empty() {
        return Ok(TargetSelection::Empty);
    }
    let mut resolved = Vec::with_capacity(names.len());
    for name in names {
        resolved.push(resolve_one_crate(graph, name)?);
    }
    Ok(TargetSelection::Crates(resolved))
}

fn resolve_one_crate(graph: &WorkspaceGraph, name: &str) -> BuildResult<ResolvedCrate> {
    let node = graph.nodes.get(name).ok_or_else(|| {
        format!("package {name:?}: expected a workspace crate from cargo metadata")
    })?;
    Ok(ResolvedCrate {
        name: node.name.clone(),
        rel_dir: node.rel_dir.clone(),
        requires_display: node.requires_display,
    })
}

fn dispatch_selection(
    root: &Path,
    runner: &dyn Runner,
    command: &str,
    options: &ScopedOptions,
    metadata: &Metadata,
    selection: TargetSelection,
) -> BuildResult<()> {
    match selection {
        TargetSelection::DocsOnly => run_docs_only(root, runner, command, affected_base(options)),
        TargetSelection::Empty => {
            println!("No affected crates for {command}.");
            Ok(())
        }
        TargetSelection::Crates(crates) => {
            commands::run_for_crates(root, runner, command, options, metadata, &crates)
        }
    }
}

fn affected_base(options: &ScopedOptions) -> Option<&str> {
    match &options.target {
        ScopeTarget::Affected { base } => base.as_deref(),
        ScopeTarget::Packages(_) => None,
    }
}

fn run_docs_only(
    root: &Path,
    runner: &dyn Runner,
    command: &str,
    base: Option<&str>,
) -> BuildResult<()> {
    if matches!(command, "lint" | "verify") {
        println!(
            "Affected files are docs-only; skipping Cargo compilation and running docs checks."
        );
        return docs::check_changed(root, runner, base);
    }
    println!("Affected files are docs-only; skipping Cargo {command}.");
    Ok(())
}
