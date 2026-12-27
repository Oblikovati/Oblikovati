// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    process::{BuildResult, Runner},
    release_config::{ReleasedDependency, validate_pin},
    tree::read_text,
};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct UpstreamRelease {
    draft: bool,
    prerelease: bool,
    assets: Vec<ReleaseAsset>,
}
#[derive(Deserialize)]
struct ReleaseAsset {
    name: String,
    #[serde(default)]
    digest: Option<String>,
}
#[path = "martensite_release.rs"]
mod martensite_release;
#[derive(Deserialize)]
struct CargoLock {
    package: Vec<LockedPackage>,
}
#[derive(Debug, Deserialize)]
struct LockedPackage {
    name: String,
    version: String,
    source: Option<String>,
}

/// Admit the same source Cargo locked; example: `require_locked_source(root, &package)?` before executing SDK tooling.
pub(crate) fn require_locked_source(
    root: &Path,
    package: &crate::fetched_source::FetchedPackage,
) -> BuildResult<()> {
    let lock = read_lockfile(&root.join("Cargo.lock"))?;
    let expected = unique_locked_package(&lock, &package.name)?;
    if package.source.is_none()
        || package.source != expected.source
        || package.version != expected.version
    {
        return Err(format!(
            "Cargo source {} {} {:?}: expected locked {} {:?}",
            package.name, package.version, package.source, expected.version, expected.source
        ));
    }
    Ok(())
}

fn read_lockfile(path: &Path) -> BuildResult<CargoLock> {
    toml::from_str(&read_text(path)?).map_err(|error| {
        format!(
            "{}: expected Cargo.lock package records: {error}",
            path.display()
        )
    })
}

fn unique_locked_package<'a>(lock: &'a CargoLock, name: &str) -> BuildResult<&'a LockedPackage> {
    let mut found = lock.package.iter().filter(|entry| entry.name == name);
    let package = found
        .next()
        .ok_or_else(|| format!("Cargo source {name:?}: expected a lockfile package"))?;
    if found.next().is_some() {
        return Err(format!(
            "Cargo source {name:?}: expected one lockfile package, found multiple versions"
        ));
    }
    Ok(package)
}

pub(crate) fn check_pins(root: &Path) -> BuildResult<()> {
    let config = crate::release_config::load(root)?;
    for dependency in [&config.api, &config.kernel] {
        locked_crates(&root.join("Cargo.lock"), dependency)?;
    }
    check_renderer_pin(root)
}

/// Verify the pinned renderer SDK before using its tools.
/// For example, call `check_renderer_pin(root)?` before locating its installer.
const REQUIRED_RENDERER_CRATES: &[&str] = &[
    "martensite-vulkan",
    "martensite-render-core",
    "martensite-webgpu",
    "martensite-tkv3d",
];

pub(crate) fn check_renderer_pin(root: &Path) -> BuildResult<()> {
    let config = crate::release_config::load(root)?;
    validate_pin(&config.kernel)?;
    let lock = read_lockfile(&root.join("Cargo.lock"))?;
    for required in REQUIRED_RENDERER_CRATES {
        if !lock.package.iter().any(|p| p.name == *required) {
            return Err(format!(
                "renderer lock: missing {required}; expected both renderer toolkits"
            ));
        }
    }
    for pkg in lock
        .package
        .iter()
        .filter(|p| p.name.starts_with("martensite-"))
    {
        verify_renderer_package(pkg, &config.kernel.revision)?;
    }
    Ok(())
}

fn verify_renderer_package(package: &LockedPackage, revision: &str) -> BuildResult<()> {
    let expected =
        format!("git+https://github.com/Oblikovati/Martensite?rev={revision}#{revision}");
    if package.source.as_deref() != Some(expected.as_str()) {
        return Err(format!(
            "renderer {} source {:?}: expected {expected}",
            package.name, package.source
        ));
    }
    Ok(())
}

pub(crate) fn verify_release(
    root: &Path,
    runner: &dyn Runner,
    dependency: &ReleasedDependency,
    names: &[String],
) -> BuildResult<()> {
    validate_pin(dependency)?;
    let tag = format!("v{}", dependency.version);
    let release = fetch_upstream_release(root, runner, &dependency.repository, &tag)?;
    if dependency.repository == "Oblikovati/Martensite" {
        martensite_release::verify(root, runner, dependency, &release, names)?;
    } else {
        require_assets(&release, dependency, names)?;
    }
    verify_remote_tag_commit(root, runner, dependency, &tag)
}

fn fetch_upstream_release(
    root: &Path,
    runner: &dyn Runner,
    repository: &str,
    tag: &str,
) -> BuildResult<UpstreamRelease> {
    let endpoint = format!("repos/{repository}/releases/tags/{tag}");
    let output = runner.output(root, "gh", &["api", &endpoint])?;
    serde_json::from_str(&output)
        .map_err(|error| format!("release {endpoint}: expected GitHub release metadata: {error}"))
}

fn verify_remote_tag_commit(
    root: &Path,
    runner: &dyn Runner,
    dependency: &ReleasedDependency,
    tag: &str,
) -> BuildResult<()> {
    let repository = format!("https://github.com/{}.git", dependency.repository);
    let tag_ref = format!("refs/tags/{tag}");
    let peeled = format!("{tag_ref}^{{}}");
    let refs = runner.output(root, "git", &["ls-remote", &repository, &tag_ref, &peeled])?;
    let revision = release_commit(&refs, &tag_ref)?;
    if revision != dependency.revision {
        return Err(format!(
            "release {tag} commit {revision:?}: expected {}",
            dependency.revision
        ));
    }
    Ok(())
}

fn require_assets(
    release: &UpstreamRelease,
    dep: &ReleasedDependency,
    names: &[String],
) -> BuildResult<()> {
    let (repo, ver) = (&dep.repository, &dep.version);
    if release.draft || release.prerelease || names.is_empty() {
        let msg = "expected a published stable release with consumed crates";
        return Err(format!("{repo} v{ver}: {msg}"));
    }
    for name in names {
        let file = format!("{name}-{ver}.crate");
        if !release.assets.iter().any(|a| a.name == file) {
            return Err(format!(
                "{repo}: missing owner-tested release package {file}"
            ));
        }
    }
    Ok(())
}

fn release_commit(refs: &str, tag: &str) -> BuildResult<String> {
    let lines = refs
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .collect::<Vec<_>>();
    lines
        .iter()
        .find(|(_, name)| *name == format!("{tag}^{{}}"))
        .or_else(|| lines.iter().find(|(_, name)| *name == tag))
        .map(|(revision, _)| revision.to_string())
        .ok_or_else(|| format!("tag {tag:?}: expected a fetchable dependency release"))
}

pub(crate) fn locked_crates(
    lock_path: &Path,
    dep: &ReleasedDependency,
) -> BuildResult<Vec<String>> {
    validate_pin(dep)?;
    let lock = read_lockfile(lock_path)?;
    let mut names = Vec::new();
    for pkg in lock.package.iter().filter(|p| owned_package(&p.name, dep)) {
        verify_locked(pkg, dep)?;
        names.push(pkg.name.clone());
    }
    if names.is_empty() {
        return Err(format!(
            "{}: expected a consumed released crate from {}",
            lock_path.display(),
            dep.repository
        ));
    }
    Ok(names)
}

fn owned_package(name: &str, dependency: &ReleasedDependency) -> bool {
    if dependency.repository.ends_with("Oblikovati.API") {
        return name == "oblikovati-api";
    }
    name.starts_with("martensite-")
}

fn verify_locked(package: &LockedPackage, dependency: &ReleasedDependency) -> BuildResult<()> {
    let repository = format!("git+https://github.com/{}", dependency.repository);
    let source = package.source.as_deref().unwrap_or_default();
    let base = source
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .trim_end_matches(".git");
    if (dependency.repository.ends_with("Oblikovati.API") && package.version != dependency.version)
        || base != repository
        || !source.ends_with(&format!("#{}", dependency.revision))
    {
        return Err(format!(
            "locked {} {} source {source:?}: expected released {} at {}",
            package.name, package.version, dependency.version, dependency.revision
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "dependencies_tests.rs"]
mod tests;
