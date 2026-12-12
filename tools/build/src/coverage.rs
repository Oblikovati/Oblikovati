// SPDX-License-Identifier: GPL-2.0-only
//! Per-crate production line-coverage verification excluding test sources and BDD crates.

use crate::{cargo_tree::Metadata, process::BuildResult};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
struct CoverageReport {
    data: Vec<CoverageUnit>,
}

#[derive(Deserialize)]
struct CoverageUnit {
    files: Vec<CoverageFile>,
}

#[derive(Deserialize)]
struct CoverageFile {
    filename: String,
    summary: CoverageSummary,
}

#[derive(Deserialize)]
struct CoverageSummary {
    lines: LineCount,
}

#[derive(Deserialize)]
struct LineCount {
    count: u64,
    covered: u64,
}

/// Returns `true` when `path` is a test source or test-helper file that must not
/// inflate production library line coverage.
pub(crate) fn is_test_source(package_dir: &Path, path: &Path) -> bool {
    let relative = path.strip_prefix(package_dir).unwrap_or(path);
    let in_test_dir = relative.components().any(is_test_dir_component);
    in_test_dir || has_test_filename(relative)
}

fn is_test_dir_component(component: std::path::Component<'_>) -> bool {
    component.as_os_str().to_str().is_some_and(|name| {
        name == "tests"
            || name == "unit_tests"
            || name.ends_with("_tests")
            || name.ends_with("_test")
    })
}

fn has_test_filename(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            name == "tests.rs"
                || name.ends_with("_tests.rs")
                || name.ends_with("_test.rs")
                || name.starts_with("test_")
                || name.starts_with("tests_")
        })
}

/// Default fail-closed production line-coverage threshold for every non-BDD crate.
pub(crate) const DEFAULT_MIN_COVERAGE_RATIO: f64 = 0.80;

/// Frozen `#4298` legacy strangler crates retained solely for `crates/bdd-legacy`.
/// New production `.rs` files in these surfaces are blocked by `archguard::ratchets`;
/// delete each entry as `#4298` retires the legacy surface.
pub(crate) const LEGACY_STRANGLER_FLOORS: &[(&str, f64)] = &[
    ("oblikovati-model", 0.68),
    ("oblikovati-session", 0.68),
    ("oblikovati-automation", 0.69),
    ("oblikovati-gui", 0.35),
    ("oblikovati-head", 0.39),
];

/// Non-legacy M50 subtrees inside strangler-host crates that MUST strictly exceed 80%.
pub(crate) const REQUIRED_M50_SUBTREES: &[(&str, &str)] = &[
    ("oblikovati-gui", "src/declarative"),
    ("oblikovati-head", "src/runtime"),
];

pub(crate) fn is_bdd_package(name: &str) -> bool {
    matches!(name, "oblikovati-bdd" | "oblikovati-bdd-legacy")
}

pub(crate) fn has_bdd_package(workspace: &Metadata) -> bool {
    workspace
        .packages
        .iter()
        .any(|package| package.name == "oblikovati-bdd")
}

pub(crate) fn check_coverage(json: &str, workspace: &Metadata) -> BuildResult<()> {
    let packages: Vec<String> = workspace
        .packages
        .iter()
        .filter(|pkg| !is_bdd_package(&pkg.name))
        .map(|pkg| pkg.name.clone())
        .collect();
    check_packages_coverage(json, workspace, &packages)
}

/// Verify fail-closed production-only line coverage for the requested workspace packages.
pub(crate) fn check_packages_coverage(
    json: &str,
    workspace: &Metadata,
    packages: &[String],
) -> BuildResult<()> {
    check_packages_coverage_metrics(json, workspace, packages).map(|_| ())
}

/// Verify fail-closed production-only line coverage and return rounded per-crate percentages.
pub(crate) fn check_packages_coverage_metrics(
    json: &str,
    workspace: &Metadata,
    packages: &[String],
) -> BuildResult<BTreeMap<String, f64>> {
    let report: CoverageReport =
        serde_json::from_str(json).map_err(|error| format!("coverage JSON: {error}"))?;
    let merged = merge_normalized_files(&report, &workspace.workspace_root);
    let totals = aggregate_package_totals(&merged, workspace);
    let mut metrics = BTreeMap::new();
    for name in packages.iter().filter(|name| !is_bdd_package(name)) {
        metrics.insert(name.clone(), verify_package_coverage(name, &totals)?);
        verify_required_subtrees(name, &merged, workspace, &mut metrics)?;
    }
    Ok(metrics)
}

fn legacy_strangler_floor(name: &str) -> Option<f64> {
    LEGACY_STRANGLER_FLOORS
        .iter()
        .find(|(pkg, _)| *pkg == name)
        .map(|(_, floor)| *floor)
}

fn verify_package_coverage(name: &str, totals: &BTreeMap<String, (u64, u64)>) -> BuildResult<f64> {
    let (covered, count) = totals.get(name).copied().unwrap_or_default();
    if let Some(floor) = legacy_strangler_floor(name) {
        if count == 0 || (covered as f64 / count as f64) < floor {
            return Err(format!(
                "{name} line coverage {covered}/{count}: expected at least {:.0}% (#4298 frozen legacy floor)",
                floor * 100.0
            ));
        }
        let pct = 100.0 * covered as f64 / count as f64;
        println!(
            "{name} line coverage: {pct:.2}% ({covered}/{count}) [#4298 legacy floor >= {:.0}%]",
            floor * 100.0
        );
        return Ok((pct * 100.0).round() / 100.0);
    }
    verify_strict_eighty(name, covered, count)
}

fn verify_required_subtrees(
    package_name: &str,
    by_path: &BTreeMap<PathBuf, (u64, u64)>,
    workspace: &Metadata,
    metrics: &mut BTreeMap<String, f64>,
) -> BuildResult<()> {
    let Some(pkg) = workspace.packages.iter().find(|p| p.name == package_name) else {
        return Ok(());
    };
    let pkg_dir = pkg.manifest_path.parent().unwrap_or(Path::new("."));
    for &(host_pkg, rel_subtree) in REQUIRED_M50_SUBTREES {
        if host_pkg != package_name {
            continue;
        }
        let subtree_dir = pkg_dir.join(rel_subtree);
        let (covered, count) = aggregate_subtree_totals(by_path, pkg_dir, &subtree_dir);
        let label = format!("{package_name}::{rel_subtree}");
        let pct = verify_strict_eighty(&label, covered, count)?;
        metrics.insert(label, pct);
    }
    Ok(())
}

fn aggregate_subtree_totals(
    by_path: &BTreeMap<PathBuf, (u64, u64)>,
    pkg_dir: &Path,
    subtree_dir: &Path,
) -> (u64, u64) {
    let mut total = (0u64, 0u64);
    for (path, &(covered, count)) in by_path {
        if path.starts_with(subtree_dir) && !is_test_source(pkg_dir, path) {
            total.0 += covered;
            total.1 += count;
        }
    }
    total
}

fn verify_strict_eighty(label: &str, covered: u64, count: u64) -> BuildResult<f64> {
    if count == 0 || (covered as f64 / count as f64) <= DEFAULT_MIN_COVERAGE_RATIO {
        return Err(format!(
            "{label} line coverage {covered}/{count}: expected strictly greater than 80%"
        ));
    }
    let pct = 100.0 * covered as f64 / count as f64;
    println!("{label} line coverage: {pct:.2}% ({covered}/{count})");
    Ok((pct * 100.0).round() / 100.0)
}

fn merge_normalized_files(
    report: &CoverageReport,
    workspace_root: &Path,
) -> BTreeMap<PathBuf, (u64, u64)> {
    let mut by_path = BTreeMap::<PathBuf, (u64, u64)>::new();
    for file in report.data.iter().flat_map(|unit| &unit.files) {
        let path = normalize_coverage_path(&file.filename, workspace_root);
        let entry = by_path.entry(path).or_default();
        entry.0 = entry.0.max(file.summary.lines.covered);
        entry.1 = entry.1.max(file.summary.lines.count);
    }
    by_path
}

fn aggregate_package_totals(
    by_path: &BTreeMap<PathBuf, (u64, u64)>,
    workspace: &Metadata,
) -> BTreeMap<String, (u64, u64)> {
    let mut totals = BTreeMap::<String, (u64, u64)>::new();
    for (path, &counts) in by_path {
        record_file_for_packages(path, counts, workspace, &mut totals);
    }
    totals
}

fn record_file_for_packages(
    path: &Path,
    counts: (u64, u64),
    workspace: &Metadata,
    totals: &mut BTreeMap<String, (u64, u64)>,
) {
    for pkg in workspace
        .packages
        .iter()
        .filter(|p| !is_bdd_package(&p.name))
    {
        let dir = pkg.manifest_path.parent().unwrap_or(Path::new("."));
        if path.starts_with(dir) && !is_test_source(dir, path) {
            let total = totals.entry(pkg.name.clone()).or_default();
            total.0 += counts.0;
            total.1 += counts.1;
        }
    }
}

fn normalize_coverage_path(filename: &str, workspace_root: &Path) -> PathBuf {
    let raw = if let Some(rel) = filename.strip_prefix("/src/") {
        workspace_root.join(rel)
    } else {
        PathBuf::from(filename)
    };
    let mut out = PathBuf::new();
    for comp in raw.components() {
        if comp == std::path::Component::ParentDir {
            out.pop();
        } else {
            out.push(comp);
        }
    }
    out
}

#[cfg(test)]
#[path = "coverage_tests.rs"]
mod tests;
