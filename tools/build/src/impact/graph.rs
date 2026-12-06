// SPDX-License-Identifier: GPL-2.0-only
//! Workspace Cargo dependency graph supporting forward and reverse transitive closures.

use crate::{
    cargo_tree::{Metadata, Package, requires_display},
    process::{BuildResult, Runner, SystemRunner},
};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    path::Path,
};

/// One workspace crate node in the Cargo dependency graph.
#[derive(Debug, Clone)]
pub struct CrateNode {
    pub name: String,
    pub rel_dir: String,
    pub requires_display: bool,
    pub forward_deps: BTreeSet<String>,
}

/// Workspace dependency graph supporting forward and reverse transitive closures.
#[derive(Debug, Clone)]
pub struct WorkspaceGraph {
    pub nodes: BTreeMap<String, CrateNode>,
    pub reverse_deps: BTreeMap<String, BTreeSet<String>>,
}

impl WorkspaceGraph {
    /// Build a workspace dependency graph (normal + dev + build edges) from `cargo metadata`.
    pub(crate) fn from_metadata(root: &Path, metadata: &Metadata) -> BuildResult<Self> {
        let member_ids: BTreeSet<&str> = metadata
            .workspace_members
            .iter()
            .map(String::as_str)
            .collect();
        let member_names: BTreeSet<String> = metadata
            .packages
            .iter()
            .filter(|pkg| member_ids.contains(pkg.id.as_str()))
            .map(|pkg| pkg.name.clone())
            .collect();
        let mut nodes = BTreeMap::new();
        for pkg in metadata
            .packages
            .iter()
            .filter(|pkg| member_ids.contains(pkg.id.as_str()))
        {
            let node = build_crate_node(root, pkg, &member_names)?;
            nodes.insert(node.name.clone(), node);
        }
        Ok(Self::from_nodes(nodes))
    }

    /// Construct a dependency graph from explicit crate nodes.
    /// Example: `let graph = WorkspaceGraph::from_nodes(nodes);`.
    pub fn from_nodes(nodes: BTreeMap<String, CrateNode>) -> Self {
        let mut reverse_deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for name in nodes.keys() {
            reverse_deps.entry(name.clone()).or_default();
        }
        for (name, node) in &nodes {
            for dep in &node.forward_deps {
                reverse_deps
                    .entry(dep.clone())
                    .or_default()
                    .insert(name.clone());
            }
        }
        Self {
            nodes,
            reverse_deps,
        }
    }

    /// Return the crate owning `rel_path` by longest directory prefix.
    pub(crate) fn owner_of(&self, rel_path: &str) -> Option<&str> {
        self.nodes
            .values()
            .filter(|node| path_within(&node.rel_dir, rel_path))
            .max_by_key(|node| node.rel_dir.len())
            .map(|node| node.name.as_str())
    }

    /// Compute the exact reverse transitive closure starting from `seeds`.
    pub(crate) fn reverse_closure(&self, seeds: &BTreeSet<String>) -> BTreeSet<String> {
        bfs_closure(seeds, |name| {
            self.nodes
                .contains_key(name)
                .then(|| self.reverse_deps.get(name))
                .flatten()
        })
    }

    /// Compute the forward transitive dependency closure of `root_crate` (including itself).
    pub(crate) fn forward_closure(&self, root_crate: &str) -> BTreeSet<String> {
        let mut seeds = BTreeSet::new();
        if self.nodes.contains_key(root_crate) {
            seeds.insert(root_crate.to_owned());
        }
        bfs_closure(&seeds, |name| {
            self.nodes.get(name).map(|node| &node.forward_deps)
        })
    }
}

/// Load the live repository workspace graph from `cargo metadata`.
/// Example: `let graph = oblikovati_build::impact::load_workspace_graph(std::path::Path::new("."))?;`.
pub fn load_workspace_graph(root: &Path) -> Result<WorkspaceGraph, String> {
    let metadata = load_root_metadata(root, &SystemRunner)?;
    WorkspaceGraph::from_metadata(root, &metadata)
}

/// Load `cargo metadata --locked --no-deps --format-version 1` for the repository root workspace.
pub(crate) fn load_root_metadata(root: &Path, runner: &dyn Runner) -> BuildResult<Metadata> {
    let manifest = root.join("Cargo.toml");
    let manifest_str = manifest.to_string_lossy();
    let raw = runner.output(
        root,
        "cargo",
        &[
            "metadata",
            "--locked",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
            &manifest_str,
        ],
    )?;
    serde_json::from_str(&raw)
        .map_err(|err| format!("Cargo metadata for {}: {err}", manifest.display()))
}

fn bfs_closure<'a>(
    seeds: &BTreeSet<String>,
    neighbors: impl Fn(&str) -> Option<&'a BTreeSet<String>>,
) -> BTreeSet<String> {
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    for seed in seeds {
        if neighbors(seed).is_some() && visited.insert(seed.clone()) {
            queue.push_back(seed.clone());
        }
    }
    while let Some(current) = queue.pop_front() {
        if let Some(edges) = neighbors(&current) {
            for next in edges {
                if visited.insert(next.clone()) {
                    queue.push_back(next.clone());
                }
            }
        }
    }
    visited
}

fn build_crate_node(
    root: &Path,
    pkg: &Package,
    member_names: &BTreeSet<String>,
) -> BuildResult<CrateNode> {
    let pkg_dir = pkg.manifest_path.parent().unwrap_or(root);
    let rel = pkg_dir
        .strip_prefix(root)
        .unwrap_or(pkg_dir)
        .to_string_lossy()
        .replace('\\', "/");
    let forward_deps = pkg
        .dependencies
        .iter()
        .filter(|dep| member_names.contains(&dep.name))
        .map(|dep| dep.name.clone())
        .collect();
    Ok(CrateNode {
        name: pkg.name.clone(),
        rel_dir: rel.trim_matches('/').to_owned(),
        requires_display: requires_display(pkg)?,
        forward_deps,
    })
}

fn path_within(dir: &str, path: &str) -> bool {
    if dir.is_empty() {
        return false;
    }
    path == dir
        || path
            .strip_prefix(dir)
            .is_some_and(|rest| rest.starts_with('/'))
}
