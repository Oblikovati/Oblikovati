// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    process::{BuildResult, Runner},
    tree::{read_text, source_files},
};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

#[derive(Debug, Deserialize)]
pub(crate) struct Metadata {
    pub(crate) workspace_root: PathBuf,
    pub(crate) workspace_members: Vec<String>,
    pub(crate) packages: Vec<Package>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Package {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) manifest_path: PathBuf,
    pub(crate) license: Option<String>,
    pub(crate) targets: Vec<Target>,
    pub(crate) dependencies: Vec<Dependency>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Target {
    pub(crate) name: String,
    pub(crate) kind: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Dependency {
    pub(crate) name: String,
    pub(crate) source: Option<String>,
    pub(crate) path: Option<PathBuf>,
    #[serde(default)]
    pub(crate) kind: Option<String>,
}

pub(crate) fn inventory(root: &Path, runner: &dyn Runner) -> BuildResult<Vec<Metadata>> {
    let manifests = source_files(root)?
        .into_iter()
        .filter(|path| path.file_name().is_some_and(|name| name == "Cargo.toml"));
    let mut workspaces = BTreeMap::new();
    for manifest in manifests {
        let metadata = load_manifest_metadata(root, runner, &manifest)?;
        workspaces.insert(metadata.workspace_root.clone(), metadata);
    }
    if workspaces.is_empty() {
        return Err(format!(
            "{}: expected at least one Cargo.toml",
            root.display()
        ));
    }
    for workspace in workspaces.values() {
        validate_workspace(root, workspace)?;
    }
    Ok(workspaces.into_values().collect())
}

fn load_manifest_metadata(
    root: &Path,
    runner: &dyn Runner,
    manifest: &Path,
) -> BuildResult<Metadata> {
    let path = manifest.to_string_lossy();
    let args = [
        "metadata",
        "--locked",
        "--no-deps",
        "--format-version",
        "1",
        "--manifest-path",
        &path,
    ];
    let output = runner.output(root, "cargo", &args)?;
    serde_json::from_str(&output)
        .map_err(|error| format!("Cargo metadata for {}: {error}", manifest.display()))
}

fn validate_workspace(root: &Path, workspace: &Metadata) -> BuildResult<()> {
    check_workspace_root_and_lock(root, workspace)?;
    let members = workspace.workspace_members.iter().collect::<BTreeSet<_>>();
    for package in workspace
        .packages
        .iter()
        .filter(|p| members.contains(&p.id))
    {
        validate_package(root, package)?;
    }
    Ok(())
}

fn check_workspace_root_and_lock(root: &Path, workspace: &Metadata) -> BuildResult<()> {
    if !path_within(&workspace.workspace_root, root) {
        return Err(format!(
            "workspace {}: expected a workspace inside {}",
            workspace.workspace_root.display(),
            root.display()
        ));
    }
    let lock = workspace.workspace_root.join("Cargo.lock");
    if !lock.is_file() {
        return Err(format!(
            "{}: required committed lockfile is missing",
            lock.display()
        ));
    }
    Ok(())
}

fn validate_package(root: &Path, package: &Package) -> BuildResult<()> {
    if package.license.as_deref() != Some("GPL-2.0-only") {
        return Err(format!(
            "package {} license {:?}: expected GPL-2.0-only",
            package.name, package.license
        ));
    }
    for dep in &package.dependencies {
        if dep.path.as_ref().is_some_and(|p| !path_within(p, root)) {
            return Err(format!(
                "{} dependency {}: expected a released dependency, found sibling path {:?}",
                package.name, dep.name, dep.path
            ));
        }
        validate_dependency(package, dep)?;
    }
    Ok(())
}

fn path_within(path: &Path, root: &Path) -> bool {
    if path.starts_with(root) {
        return true;
    }
    match (std::fs::canonicalize(path), std::fs::canonicalize(root)) {
        (Ok(resolved_path), Ok(resolved_root)) => resolved_path.starts_with(resolved_root),
        _ => false,
    }
}

const KERNEL_CONSUMERS: &[&str] = &[
    "oblikovati-viewport",
    "oblikovati-sketch",
    "oblikovati-part",
    "oblikovati-assembly",
    "oblikovati-drawing",
];

fn validate_dependency(package: &Package, dependency: &Dependency) -> BuildResult<()> {
    let (pkg, dep) = (&package.name, &dependency.name);
    if dep.starts_with("rustycad-") {
        return Err(format!(
            "{pkg} dependency {dep}: expected the released Martensite backend, not the retired RustyCAD namespace"
        ));
    }
    let kernel = dep.starts_with("martensite-");
    if kernel && !KERNEL_CONSUMERS.contains(&pkg.as_str()) {
        return Err(format!(
            "{pkg} imports {dep}: expected a Martensite Shared Kernel consumer or viewport boundary"
        ));
    }
    if (kernel || dep == "oblikovati-api") && dependency.source.is_none() {
        return Err(format!(
            "{pkg} dependency {dep}: expected a released Git or registry source"
        ));
    }
    Ok(())
}

pub(crate) fn requires_display(package: &Package) -> BuildResult<bool> {
    let manifest: toml::Value = toml::from_str(&read_text(&package.manifest_path)?)
        .map_err(|error| format!("{}: {error}", package.manifest_path.display()))?;
    let declared = manifest
        .get("package")
        .and_then(|value| value.get("metadata"))
        .and_then(|value| value.get("oblikovati"))
        .and_then(|value| value.get("requires-display"))
        .and_then(toml::Value::as_bool)
        .unwrap_or(false);
    Ok(declared || package.name == "oblikovati-head")
}

#[cfg(test)]
#[path = "cargo_tree_tests.rs"]
pub(crate) mod tests;
