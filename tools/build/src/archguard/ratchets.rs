// SPDX-License-Identifier: GPL-2.0-only
//! Anti-deletion capability ratchets and dead-dependency spoofing checks.

use crate::{
    archguard::{ast::CrateAstSummary, rules::CrateRule},
    cargo_tree::{Metadata, Package},
    process::BuildResult,
    tree::read_text,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use walkdir::WalkDir;

/// Exact 8fdd9b04d AST baseline of distinct `METHOD_*` constants wired across `crates/*/src/`.
pub(crate) const MIN_WIRED_METHODS: usize = 689;

/// Exact 8fdd9b04d baseline of Cucumber `#[given]`/`#[when]`/`#[then]` bindings.
pub(crate) const MIN_BDD_STEP_BINDINGS: usize = 30_000;

/// Checks per-crate dead-dependency spoofing and `unused_crate_dependencies = "deny"` hygiene.
pub(crate) fn check_crate_hygiene(
    package: &Package,
    rule: &CrateRule,
    summary: &CrateAstSummary,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    if package.name == "oblikovati-viewport" {
        for (dep_name, crate_ident) in [
            ("martensite-vulkan", "martensite_vulkan"),
            ("martensite-tkv3d", "martensite_tkv3d"),
        ] {
            let declared = package.dependencies.iter().any(|d| d.name == dep_name);
            if !declared || !summary.referenced_crates.contains(crate_ident) {
                violations.push(format!(
                    "Ratchet: oblikovati-viewport must declare and actively reference `{crate_ident}` in src/ (prevents dead-dependency spoofing)"
                ));
            }
        }
        if !summary.has_native_windowing {
            violations.push(
                "Ratchet: oblikovati-viewport/src must retain live native OS windowing symbols (X11/Wayland/Win32/WasmWindow)".into(),
            );
        }
    }
    if package.name == "oblikovati-gui" {
        let declared = package.dependencies.iter().any(|d| d.name == "imgui");
        if !declared || !summary.referenced_crates.contains("imgui") {
            violations.push(
                "Ratchet: oblikovati-gui must declare and actively reference `imgui` in src/ (prevents silent Dear ImGui deletion)".into(),
            );
        }
    }
    if rule.is_bounded_context {
        check_unused_crate_deps_lint(package, violations)?;
    }
    Ok(())
}

fn check_unused_crate_deps_lint(
    package: &Package,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    let manifest_text = read_text(&package.manifest_path)?;
    let manifest: toml::Value = toml::from_str(&manifest_text)
        .map_err(|error| format!("{}: {error}", package.manifest_path.display()))?;
    let denied = manifest
        .get("lints")
        .and_then(|l| l.get("rust"))
        .and_then(|r| r.get("unused_crate_dependencies"))
        .and_then(|v| {
            v.as_str()
                .map(|s| s == "deny" || s == "forbid")
                .or_else(|| {
                    v.get("level")
                        .and_then(toml::Value::as_str)
                        .map(|s| s == "deny" || s == "forbid")
                })
        })
        .unwrap_or(false);
    if !denied {
        violations.push(format!(
            "Hygiene: Bounded-Context crate {} must set `unused_crate_dependencies = \"deny\"` in [lints.rust]",
            package.name
        ));
    }
    Ok(())
}

/// Checks repository-wide anti-deletion capability ratchets across the real Oblikovati workspace.
pub(crate) fn check_global_ratchets(
    root: &Path,
    workspace: &Metadata,
    summaries: &BTreeMap<String, CrateAstSummary>,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    // 1. Require core presentation crates to remain present (cannot delete crate to bypass hygiene).
    for required in ["oblikovati-gui", "oblikovati-viewport", "oblikovati-head"] {
        if !workspace.packages.iter().any(|pkg| pkg.name == required) {
            violations.push(format!(
                "Ratchet: required presentation/host crate {required} is missing from workspace"
            ));
        }
    }

    // 2. Distinct wired `METHOD_*` constants across crates/*/src/.
    let mut wired_methods = BTreeSet::new();
    for (crate_name, summary) in summaries {
        if crate_name != "oblikovati-build" {
            wired_methods.extend(summary.referenced_methods.iter().cloned());
        }
    }
    if wired_methods.len() < MIN_WIRED_METHODS {
        violations.push(format!(
            "Ratchet: wired METHOD_* count dropped to {} (minimum baseline is {MIN_WIRED_METHODS})",
            wired_methods.len()
        ));
    }

    // 3. Cucumber BDD step-binding count ratchet across crates/**/tests and crates/bdd.
    let bdd_bindings = count_cucumber_step_bindings(root)?;
    if bdd_bindings < MIN_BDD_STEP_BINDINGS {
        violations.push(format!(
            "Ratchet: Cucumber step-binding count dropped to {bdd_bindings} (minimum baseline is {MIN_BDD_STEP_BINDINGS})"
        ));
    }

    Ok(())
}

/// Counts `#[given(...)]`, `#[when(...)]`, and `#[then(...)]` attributes across test suites.
pub(crate) fn count_cucumber_step_bindings(root: &Path) -> BuildResult<usize> {
    let crates_dir = root.join("crates");
    if !crates_dir.is_dir() {
        return Ok(0);
    }
    let mut total = 0usize;
    for entry in WalkDir::new(&crates_dir) {
        let entry = entry.map_err(|error| format!("walk {}: {error}", crates_dir.display()))?;
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let in_tests_or_bdd = path
            .components()
            .any(|c| matches!(c.as_os_str().to_str(), Some("tests" | "bdd")));
        if !in_tests_or_bdd {
            continue;
        }
        let source = read_text(path)?;
        total += count_step_attrs_in_source(&source);
    }
    Ok(total)
}

pub(crate) fn count_step_attrs_in_source(source: &str) -> usize {
    let mut count = 0usize;
    let bytes = source.as_bytes();
    let mut i = 0usize;
    while i + 2 < bytes.len() {
        if bytes[i] == b'#' && bytes[i + 1] == b'[' {
            let start = i + 2;
            let rest = &source[start..];
            let trimmed = rest.trim_start();
            let step = trimmed.strip_prefix("cucumber::").unwrap_or(trimmed);
            for kw in ["given", "when", "then"] {
                if let Some(after) = step.strip_prefix(kw) {
                    let after = after.trim_start();
                    if after.starts_with('(') {
                        count += 1;
                        break;
                    }
                }
            }
        }
        i += 1;
    }
    count
}
