// SPDX-License-Identifier: GPL-2.0-only
//! Anti-deletion capability ratchets and dead-dependency spoofing checks.

use crate::{
    archguard::{
        ast::CrateAstSummary,
        bdd_reachability::{CompiledBddMetrics, count_compiled_crate},
        rules::CrateRule,
    },
    cargo_tree::{Metadata, Package},
    process::BuildResult,
    tree::{read_text, source_files},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use syn::{
    Attribute, Meta,
    visit::{self, Visit},
};

/// Exact 8fdd9b04d non-test AST baseline of distinct `METHOD_*` constants wired in `crates/*/src/`.
pub(crate) const MIN_WIRED_METHODS: usize = 685;

/// Exact 8fdd9b04d `syn`-parsed baseline of Cucumber `#[given]`/`#[when]`/`#[then]` bindings.
pub(crate) const MIN_BDD_STEP_BINDINGS: usize = 30_000;

/// Non-increasing frozen ceiling on `crates/bdd-legacy` step bindings (#4298, #4301..#4305 Waves 1-5).
pub(crate) const MAX_LEGACY_BDD_STEP_BINDINGS: usize = 18_014;

/// Non-increasing frozen ceiling on `crates/bdd-legacy` compiled Rust files (#4298, #4301..#4305 Waves 1-5).
pub(crate) const MAX_LEGACY_BDD_FILES: usize = 935;

/// Non-increasing production `.rs` file-count ceilings on frozen `#4298` legacy surfaces.
/// Prevents adding new production files under a `<80%` legacy coverage floor; all new work
/// belongs in `>80%` Bounded-Context crates, `crates/gui/src/declarative/`, or `crates/head/src/runtime/`.
pub(crate) const FROZEN_LEGACY_SURFACES: &[(&str, Option<&str>, usize)] = &[
    ("crates/model", None, 171),
    ("crates/session", None, 168),
    ("crates/automation", None, 378),
    ("crates/gui", Some("declarative"), 910),
    ("crates/head", Some("runtime"), 607),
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
        "oblikovati-bdd" => check_bdd_manifest_hygiene(package, violations)?,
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

fn check_bdd_manifest_hygiene(package: &Package, violations: &mut Vec<String>) -> BuildResult<()> {
    let manifest: toml::Value = toml::from_str(&read_text(&package.manifest_path)?)
        .map_err(|error| format!("{}: {error}", package.manifest_path.display()))?;
    if !manifest_has_publish_false(&manifest) {
        violations.push("Hygiene: oblikovati-bdd must set `publish = false` in [package]".into());
    }
    if !manifest_rust_lint_is(&manifest, "unsafe_code", &["forbid"]) {
        violations.push(
            "Hygiene: oblikovati-bdd must set `unsafe_code = \"forbid\"` in [lints.rust]".into(),
        );
    }
    if !manifest_denies_unused_deps(&manifest) {
        violations.push("Hygiene: oblikovati-bdd must set `unused_crate_dependencies = \"deny\"` in [lints.rust]".into());
    }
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
    check_bdd_binding_ratchet(root, violations)?;
    check_frozen_legacy_surfaces(root, violations)?;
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

fn check_bdd_binding_ratchet(root: &Path, violations: &mut Vec<String>) -> BuildResult<()> {
    let bdd = count_compiled_crate(&root.join("crates/bdd"), count_step_attrs_in_source)?;
    let legacy = count_compiled_crate(&root.join("crates/bdd-legacy"), count_step_attrs_in_source)?;
    let total = bdd.bindings + legacy.bindings;
    if total < MIN_BDD_STEP_BINDINGS {
        violations.push(format!(
            "Ratchet: compiled Cucumber step-binding count dropped to {total} (minimum is {MIN_BDD_STEP_BINDINGS})"
        ));
    }
    check_legacy_bdd_ceiling(legacy, violations);
    Ok(())
}

fn check_legacy_bdd_ceiling(legacy: CompiledBddMetrics, violations: &mut Vec<String>) {
    if legacy.bindings > MAX_LEGACY_BDD_STEP_BINDINGS {
        violations.push(format!(
            "Ratchet: crates/bdd-legacy step bindings grew to {} (frozen ceiling is {MAX_LEGACY_BDD_STEP_BINDINGS}; add new steps to crates/bdd, #4298)",
            legacy.bindings
        ));
    }
    if legacy.files > MAX_LEGACY_BDD_FILES {
        violations.push(format!(
            "Ratchet: crates/bdd-legacy compiled files grew to {} (frozen ceiling is {MAX_LEGACY_BDD_FILES}; add new modules to crates/bdd, #4298)",
            legacy.files
        ));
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

pub(crate) fn check_frozen_legacy_surfaces(
    root: &Path,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    for &(pkg_rel, excluded_subdir, ceiling) in FROZEN_LEGACY_SURFACES {
        let count = count_frozen_surface_prod_files(root, pkg_rel, excluded_subdir)?;
        if count > ceiling {
            let label = match excluded_subdir {
                Some(sub) => format!("{pkg_rel}/src (outside {sub}/)"),
                None => format!("{pkg_rel}/src"),
            };
            violations.push(format!(
                "Ratchet: frozen #4298 legacy surface {label} grew to {count} production .rs files (ceiling is {ceiling}; place new code in a >80% Bounded-Context crate, crates/gui/src/declarative/, or crates/head/src/runtime/)"
            ));
        }
    }
    Ok(())
}

pub(crate) fn count_frozen_surface_prod_files(
    root: &Path,
    pkg_rel: &str,
    excluded_subdir: Option<&str>,
) -> BuildResult<usize> {
    let pkg_dir = root.join(pkg_rel);
    let src_dir = pkg_dir.join("src");
    if !src_dir.is_dir() {
        return Ok(0);
    }
    let excluded = excluded_subdir.map(|sub| src_dir.join(sub));
    let count = source_files(&src_dir)?
        .into_iter()
        .filter(|p| is_frozen_prod_rs_file(&pkg_dir, excluded.as_deref(), p))
        .count();
    Ok(count)
}

fn is_frozen_prod_rs_file(pkg_dir: &Path, excluded: Option<&Path>, path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()) == Some("rs")
        && excluded.is_none_or(|ex| !path.starts_with(ex))
        && !crate::coverage::is_test_source(pkg_dir, path)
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

/// Counts compiled `#[given]`, `#[when]`, and `#[then]` attributes across `crates/bdd` and `crates/bdd-legacy`.
#[allow(dead_code)]
pub(crate) fn count_cucumber_step_bindings(root: &Path) -> BuildResult<usize> {
    let bdd = count_compiled_crate(&root.join("crates/bdd"), count_step_attrs_in_source)?;
    let legacy = count_compiled_crate(&root.join("crates/bdd-legacy"), count_step_attrs_in_source)?;
    Ok(bdd.bindings + legacy.bindings)
}

pub(crate) fn count_step_attrs_in_source(source: &str) -> BuildResult<usize> {
    let parsed = syn::parse_file(source).map_err(|error| format!("syn step parse: {error}"))?;
    let mut counter = StepAttrCounter { count: 0 };
    counter.visit_file(&parsed);
    Ok(counter.count)
}

struct StepAttrCounter {
    count: usize,
}

impl<'ast> Visit<'ast> for StepAttrCounter {
    fn visit_attribute(&mut self, attr: &'ast Attribute) {
        if is_cucumber_step_attr(attr) {
            self.count += 1;
        }
        visit::visit_attribute(self, attr);
    }
}

fn is_cucumber_step_attr(attr: &Attribute) -> bool {
    if !matches!(attr.meta, Meta::List(_)) {
        return false;
    }
    let segs: Vec<String> = attr
        .path()
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect();
    let last = segs.last().map(String::as_str);
    let is_kw = matches!(last, Some("given" | "when" | "then"));
    is_kw && (segs.len() == 1 || (segs.len() == 2 && segs[0] == "cucumber"))
}
