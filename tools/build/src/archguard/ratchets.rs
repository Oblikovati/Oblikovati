// SPDX-License-Identifier: GPL-2.0-only
//! Anti-deletion capability ratchets and dead-dependency spoofing checks.

use crate::{
    archguard::{ast::CrateAstSummary, rules::CrateRule, step_checks::check_step_ratchets},
    bdd_crates::is_bdd_package,
    cargo_tree::{Metadata, Package},
    process::BuildResult,
    tree::{read_text, source_files},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// Exact 8fdd9b04d non-test AST baseline of distinct `METHOD_*` constants wired in `crates/*/src/`.
pub(crate) const MIN_WIRED_METHODS: usize = 685;

/// Exact 8fdd9b04d `syn`-parsed baseline of Cucumber `#[given]`/`#[when]`/`#[then]` bindings
/// enforced exclusively on strict black-box `crates/bdd` (`crates/bdd-legacy` deleted in #4308).
pub(crate) const MIN_BDD_STEP_BINDINGS: usize = 30_000;

/// Retired M50 legacy horizontal strangler crate paths that must never return (`#4308`).
pub(crate) const RETIRED_LEGACY_CRATES: &[&str] = &[
    "crates/bdd-legacy",
    "crates/model",
    "crates/session",
    "crates/automation",
    "crates/persistence",
    "crates/martensite",
];

/// Exact 8fdd9b04d baseline of tracked `.opd` / `.obk` CAD fixtures in the repository.
pub(crate) const MIN_CAD_FIXTURES: usize = 44;

/// Checks per-crate dead-dependency spoofing and `unused_crate_dependencies = "deny"` hygiene.
pub(crate) fn check_crate_hygiene(
    package: &Package,
    rule: &CrateRule,
    summary: &CrateAstSummary,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    check_package_specific_hygiene(package, summary, violations)?;
    check_no_test_support_feature(package, violations)?;
    if rule.enforces_bc_strict() {
        check_unused_crate_deps_lint(package, violations)?;
    }
    crate::deps::sync::check_member_manifest_inheritance(
        &package.manifest_path,
        &package.name,
        violations,
    )
}

fn check_package_specific_hygiene(
    package: &Package,
    summary: &CrateAstSummary,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    match package.name.as_str() {
        "oblikovati-viewport" => check_viewport_hygiene(package, summary, violations),
        "oblikovati-gui" => check_gui_hygiene(package, summary, violations),
        name if is_bdd_package(name) => check_bdd_manifest_hygiene(package, violations)?,
        _ => {}
    }
    Ok(())
}

fn check_viewport_hygiene(
    package: &Package,
    summary: &CrateAstSummary,
    violations: &mut Vec<String>,
) {
    for (dep_name, ident) in [
        ("martensite-vulkan", "martensite_vulkan"),
        ("martensite-tkv3d", "martensite_tkv3d"),
    ] {
        require_live_dep(package, summary, dep_name, ident, violations);
    }
    if !summary.has_native_windowing {
        violations.push("Ratchet: oblikovati-viewport/src must retain native OS windowing".into());
    }
}

fn require_live_dep(
    package: &Package,
    summary: &CrateAstSummary,
    dep_name: &str,
    ident: &str,
    violations: &mut Vec<String>,
) {
    let declared = package.dependencies.iter().any(|d| d.name == dep_name);
    if !declared || !summary.referenced_crates.contains(ident) {
        violations.push(format!(
            "Ratchet: {} must declare and reference `{ident}` in src/",
            package.name
        ));
    }
}

fn check_gui_hygiene(package: &Package, summary: &CrateAstSummary, violations: &mut Vec<String>) {
    require_live_dep(package, summary, "imgui", "imgui", violations);
}

fn check_no_test_support_feature(
    package: &Package,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    let manifest: toml::Value = toml::from_str(&read_text(&package.manifest_path)?)
        .map_err(|error| format!("{}: {error}", package.manifest_path.display()))?;
    let has_feature = manifest
        .get("features")
        .and_then(toml::Value::as_table)
        .is_some_and(|features| features.contains_key("test-support"));
    if has_feature {
        violations.push(format!(
            "Hygiene: {} ({}) must not declare a `test-support` Cargo feature",
            package.name,
            package.manifest_path.display()
        ));
    }
    Ok(())
}

fn check_unused_crate_deps_lint(
    package: &Package,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    let manifest: toml::Value = toml::from_str(&read_text(&package.manifest_path)?)
        .map_err(|error| format!("{}: {error}", package.manifest_path.display()))?;
    if !manifest_denies_unused_deps(&manifest) {
        violations.push(format!(
            "Hygiene: Bounded Context {} must set `unused_crate_dependencies = \"deny\"` in [lints.rust]",
            package.name
        ));
    }
    Ok(())
}

/// Each setting that a crate with live scenarios must have, and if the manifest has it.
fn bdd_manifest_settings(manifest: &toml::Value) -> [(bool, &'static str); 3] {
    [
        (
            manifest_has_publish_false(manifest),
            "`publish = false` in [package]",
        ),
        (
            manifest_rust_lint_is(manifest, "unsafe_code", &["forbid"]),
            "`unsafe_code = \"forbid\"` in [lints.rust]",
        ),
        (
            manifest_denies_unused_deps(manifest),
            "`unused_crate_dependencies = \"deny\"` in [lints.rust]",
        ),
    ]
}

fn check_bdd_manifest_hygiene(package: &Package, violations: &mut Vec<String>) -> BuildResult<()> {
    let manifest: toml::Value = toml::from_str(&read_text(&package.manifest_path)?)
        .map_err(|error| format!("{}: {error}", package.manifest_path.display()))?;
    let missing = bdd_manifest_settings(&manifest)
        .into_iter()
        .filter(|(is_set, _)| !is_set);
    let message = |(_, setting)| format!("Hygiene: {} must set {setting}", package.name);
    violations.extend(missing.map(message));
    Ok(())
}

fn manifest_has_publish_false(manifest: &toml::Value) -> bool {
    manifest
        .get("package")
        .and_then(|p| p.get("publish"))
        .and_then(toml::Value::as_bool)
        == Some(false)
}

fn manifest_denies_unused_deps(manifest: &toml::Value) -> bool {
    manifest_rust_lint_is(manifest, "unused_crate_dependencies", &["deny", "forbid"])
}

fn manifest_rust_lint_is(manifest: &toml::Value, key: &str, allowed: &[&str]) -> bool {
    let Some(entry) = manifest
        .get("lints")
        .and_then(|l| l.get("rust"))
        .and_then(|r| r.get(key))
    else {
        return false;
    };
    let level = entry
        .as_str()
        .or_else(|| entry.get("level").and_then(toml::Value::as_str));
    level.is_some_and(|lvl| allowed.contains(&lvl))
}

/// Checks repository-wide anti-deletion capability ratchets across the real Oblikovati workspace.
pub(crate) fn check_global_ratchets(
    root: &Path,
    workspace: &Metadata,
    summaries: &BTreeMap<String, CrateAstSummary>,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    check_required_crates(workspace, violations);
    check_method_ratchet(summaries, violations);
    check_retired_legacy_crates(root, violations);
    check_step_ratchets(root, MIN_BDD_STEP_BINDINGS, violations)?;
    check_fixture_ratchet(root, violations)
}

fn check_required_crates(workspace: &Metadata, violations: &mut Vec<String>) {
    for required in ["oblikovati-gui", "oblikovati-viewport", "oblikovati-head"] {
        if !workspace.packages.iter().any(|pkg| pkg.name == required) {
            violations.push(format!(
                "Ratchet: required presentation/host crate {required} is missing"
            ));
        }
    }
}

fn check_method_ratchet(
    summaries: &BTreeMap<String, CrateAstSummary>,
    violations: &mut Vec<String>,
) {
    let mut wired = BTreeSet::new();
    for (crate_name, summary) in summaries {
        if crate_name != "oblikovati-build" {
            wired.extend(summary.referenced_methods.iter().cloned());
        }
    }
    if wired.len() < MIN_WIRED_METHODS {
        violations.push(format!(
            "Ratchet: wired METHOD_* count dropped to {} (minimum baseline is {MIN_WIRED_METHODS})",
            wired.len()
        ));
    }
}

pub(crate) fn check_retired_legacy_crates(root: &Path, violations: &mut Vec<String>) {
    for &rel in RETIRED_LEGACY_CRATES {
        if root.join(rel).exists() {
            violations.push(format!(
                "Ratchet: retired legacy crate {rel} must not exist (#4308)"
            ));
        }
    }
}

fn check_fixture_ratchet(root: &Path, violations: &mut Vec<String>) -> BuildResult<()> {
    let fixtures = count_cad_fixtures(root)?;
    if fixtures < MIN_CAD_FIXTURES {
        violations.push(format!(
            "Ratchet: .opd/.obk CAD fixture count dropped to {fixtures} (minimum is {MIN_CAD_FIXTURES})"
        ));
    }
    Ok(())
}

pub(crate) fn count_cad_fixtures(root: &Path) -> BuildResult<usize> {
    let files = source_files(root)?;
    let count = files
        .iter()
        .filter(|path| {
            path.extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| matches!(ext, "opd" | "obk"))
        })
        .count();
    Ok(count)
}
