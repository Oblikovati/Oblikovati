// SPDX-License-Identifier: GPL-2.0-only
//! Anti-deletion capability ratchets and dead-dependency spoofing checks.

use crate::{
    archguard::{ast::CrateAstSummary, rules::CrateRule},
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
use walkdir::WalkDir;

/// Exact 8fdd9b04d non-test AST baseline of distinct `METHOD_*` constants wired in `crates/*/src/`.
pub(crate) const MIN_WIRED_METHODS: usize = 685;

/// Exact 8fdd9b04d `syn`-parsed baseline of Cucumber `#[given]`/`#[when]`/`#[then]` bindings.
pub(crate) const MIN_BDD_STEP_BINDINGS: usize = 30_000;

/// Exact 8fdd9b04d baseline of tracked `.opd` / `.obk` CAD fixtures in the repository.
pub(crate) const MIN_CAD_FIXTURES: usize = 44;

/// Checks per-crate dead-dependency spoofing and `unused_crate_dependencies = "deny"` hygiene.
pub(crate) fn check_crate_hygiene(
    package: &Package,
    rule: &CrateRule,
    summary: &CrateAstSummary,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    if package.name == "oblikovati-viewport" {
        check_viewport_hygiene(package, summary, violations);
    }
    if package.name == "oblikovati-gui" {
        check_gui_hygiene(package, summary, violations);
    }
    if rule.enforces_bc_strict() {
        check_unused_crate_deps_lint(package, violations)?;
    }
    crate::deps::sync::check_member_manifest_inheritance(
        &package.manifest_path,
        &package.name,
        violations,
    )?;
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

fn manifest_denies_unused_deps(manifest: &toml::Value) -> bool {
    let Some(entry) = manifest
        .get("lints")
        .and_then(|l| l.get("rust"))
        .and_then(|r| r.get("unused_crate_dependencies"))
    else {
        return false;
    };
    let level = entry
        .as_str()
        .or_else(|| entry.get("level").and_then(toml::Value::as_str));
    matches!(level, Some("deny" | "forbid"))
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
    let bindings = count_cucumber_step_bindings(root)?;
    if bindings < MIN_BDD_STEP_BINDINGS {
        violations.push(format!(
            "Ratchet: Cucumber step-binding count dropped to {bindings} (minimum is {MIN_BDD_STEP_BINDINGS})"
        ));
    }
    Ok(())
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

/// Counts `#[given(...)]`, `#[when(...)]`, and `#[then(...)]` attributes via `syn`.
pub(crate) fn count_cucumber_step_bindings(root: &Path) -> BuildResult<usize> {
    let crates_dir = root.join("crates");
    if !crates_dir.is_dir() {
        return Ok(0);
    }
    let mut total = 0usize;
    for entry in WalkDir::new(&crates_dir) {
        let entry = entry.map_err(|error| format!("walk {}: {error}", crates_dir.display()))?;
        if is_bdd_rust_file(entry.path(), entry.file_type().is_file()) {
            total += count_step_attrs_in_source(&read_text(entry.path())?)?;
        }
    }
    Ok(total)
}

fn is_bdd_rust_file(path: &Path, is_file: bool) -> bool {
    is_file
        && path.extension().is_some_and(|ext| ext == "rs")
        && path
            .components()
            .any(|c| matches!(c.as_os_str().to_str(), Some("tests" | "bdd")))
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
