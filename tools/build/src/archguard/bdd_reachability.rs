// SPDX-License-Identifier: GPL-2.0-only
//! Compiled module-reachability walker for Cucumber step-binding ratchets.
//!
//! Counts only `.rs` files reachable from declared Cargo targets (`src/lib.rs`, `src/main.rs`,
//! `tests/*.rs`, or explicit `[[test]]` entries in `Cargo.toml`) via `mod foo;`,
//! `#[path = "..."] mod foo;`, and `include!("...")`. Dead orphan files on disk are never counted.

use super::step_checks::{StepCounts, count_steps};
use crate::{bdd_crates::bdd_crate_dirs, process::BuildResult, tree::read_text};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};
use syn::{
    Attribute, Expr, ExprLit, ItemMod, Lit, Macro, Meta,
    visit::{self, Visit},
};

/// Compiled module reachability and step-binding totals for one BDD crate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CompiledBddMetrics {
    pub(crate) files: usize,
    pub(crate) steps: StepCounts,
}

/// The sum of [`count_compiled_crate`] for all crates of the live scenarios in `root`.
pub(crate) fn count_bdd_crates(root: &Path) -> BuildResult<CompiledBddMetrics> {
    let mut total = CompiledBddMetrics::default();
    for folder in bdd_crate_dirs(root) {
        let metrics = count_compiled_crate(&folder)?;
        total.files += metrics.files;
        total.steps += metrics.steps;
    }
    Ok(total)
}

/// Count compiled `.rs` files and `#[given]`/`#[when]`/`#[then]` bindings for `crate_dir`.
pub(crate) fn count_compiled_crate(crate_dir: &Path) -> BuildResult<CompiledBddMetrics> {
    let mut metrics = CompiledBddMetrics::default();
    visit_compiled_crate(crate_dir, &mut |file| {
        metrics.files += 1;
        metrics.steps += count_steps(file);
    })?;
    Ok(metrics)
}

/// Give each file that Cargo compiles for `crate_dir` to `visit` one time.
///
/// # Example
/// ```ignore
/// visit_compiled_crate(&root.join("crates/bdd"), &mut |file| items += file.items.len())?;
/// ```
pub(crate) fn visit_compiled_crate(
    crate_dir: &Path,
    visit: &mut dyn FnMut(&syn::File),
) -> BuildResult<()> {
    let manifest_path = crate_dir.join("Cargo.toml");
    if !manifest_path.is_file() {
        return Ok(());
    }
    let mut visited = BTreeSet::new();
    for entry in collect_crate_roots(crate_dir, &manifest_path)? {
        walk_compiled_file(&entry, true, &mut visited, visit)?;
    }
    Ok(())
}

fn collect_crate_roots(crate_dir: &Path, manifest_path: &Path) -> BuildResult<Vec<PathBuf>> {
    let manifest: toml::Value = toml::from_str(&read_text(manifest_path)?)
        .map_err(|error| format!("{}: {error}", manifest_path.display()))?;
    let mut roots = Vec::new();
    for rel in ["src/lib.rs", "src/main.rs"] {
        let candidate = crate_dir.join(rel);
        if candidate.is_file() {
            roots.push(candidate);
        }
    }
    collect_test_roots(crate_dir, &manifest, &mut roots)?;
    Ok(roots)
}

fn collect_test_roots(
    crate_dir: &Path,
    manifest: &toml::Value,
    roots: &mut Vec<PathBuf>,
) -> BuildResult<()> {
    append_explicit_test_roots(crate_dir, manifest, roots);
    let autotests = manifest
        .get("package")
        .and_then(|p| p.get("autotests"))
        .and_then(toml::Value::as_bool)
        .unwrap_or(true);
    if autotests {
        discover_autotest_roots(&crate_dir.join("tests"), roots)?;
    }
    Ok(())
}

fn append_explicit_test_roots(crate_dir: &Path, manifest: &toml::Value, roots: &mut Vec<PathBuf>) {
    let Some(tests) = manifest.get("test").and_then(toml::Value::as_array) else {
        return;
    };
    for rel in tests.iter().filter_map(|item| item.get("path")?.as_str()) {
        let candidate = crate_dir.join(rel);
        if candidate.is_file() {
            roots.push(candidate);
        }
    }
}

fn discover_autotest_roots(tests_dir: &Path, roots: &mut Vec<PathBuf>) -> BuildResult<()> {
    if !tests_dir.is_dir() {
        return Ok(());
    }
    let entries =
        std::fs::read_dir(tests_dir).map_err(|e| format!("read {}: {e}", tests_dir.display()))?;
    for entry in entries {
        let path = entry
            .map_err(|e| format!("iterate {}: {e}", tests_dir.display()))?
            .path();
        if path.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
            roots.push(path);
        } else if path.is_dir() && path.join("main.rs").is_file() {
            roots.push(path.join("main.rs"));
        }
    }
    Ok(())
}

fn walk_compiled_file(
    path: &Path,
    flat_root: bool,
    visited: &mut BTreeSet<PathBuf>,
    visit: &mut dyn FnMut(&syn::File),
) -> BuildResult<()> {
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if !canonical.is_file() || !visited.insert(canonical.clone()) {
        return Ok(());
    }
    let source = read_text(&canonical)?;
    let parsed =
        syn::parse_file(&source).map_err(|e| format!("syn parse {}: {e}", canonical.display()))?;
    visit(&parsed);
    for (child, child_explicit) in child_modules(&canonical, &parsed, flat_root) {
        walk_compiled_file(&child, child_explicit, visited, visit)?;
    }
    Ok(())
}

fn child_modules(canonical: &Path, parsed: &syn::File, flat_root: bool) -> Vec<(PathBuf, bool)> {
    let mut collector = ChildCollector {
        base_dir: module_search_dir(canonical, flat_root),
        file_dir: canonical.parent().unwrap_or(Path::new(".")).to_path_buf(),
        children: Vec::new(),
    };
    collector.visit_file(parsed);
    collector.children
}

fn module_search_dir(file: &Path, is_crate_root: bool) -> PathBuf {
    let parent = file.parent().unwrap_or(Path::new("."));
    let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if is_crate_root || matches!(stem, "mod" | "lib" | "main") {
        parent.to_path_buf()
    } else {
        parent.join(stem)
    }
}

struct ChildCollector {
    base_dir: PathBuf,
    file_dir: PathBuf,
    children: Vec<(PathBuf, bool)>,
}

impl<'ast> Visit<'ast> for ChildCollector {
    fn visit_item_mod(&mut self, item: &'ast ItemMod) {
        let explicit = extract_path_attr(&item.attrs);
        if item.content.is_some() {
            let prev = self.base_dir.clone();
            self.base_dir = match explicit {
                Some(rel) => self.file_dir.join(rel),
                None => self.base_dir.join(item.ident.to_string()),
            };
            visit::visit_item_mod(self, item);
            self.base_dir = prev;
            return;
        }
        let ident = item.ident.to_string();
        if let Some(child) =
            resolve_external_mod(&self.base_dir, &self.file_dir, &ident, explicit.as_deref())
        {
            self.children.push((child, explicit.is_some()));
        }
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        if mac.path.is_ident("include")
            && let Ok(lit) = mac.parse_body::<syn::LitStr>()
        {
            let target = self.file_dir.join(lit.value());
            if target.is_file() {
                self.children.push((target, true));
            }
        }
        visit::visit_macro(self, mac);
    }
}

fn resolve_external_mod(
    base_dir: &Path,
    file_dir: &Path,
    ident: &str,
    explicit_path: Option<&str>,
) -> Option<PathBuf> {
    if let Some(rel) = explicit_path {
        let from_base = base_dir.join(rel);
        return from_base.is_file().then_some(from_base).or_else(|| {
            let from_file = file_dir.join(rel);
            from_file.is_file().then_some(from_file)
        });
    }
    let flat = base_dir.join(format!("{ident}.rs"));
    flat.is_file().then_some(flat).or_else(|| {
        let nested = base_dir.join(ident).join("mod.rs");
        nested.is_file().then_some(nested)
    })
}

fn extract_path_attr(attrs: &[Attribute]) -> Option<String> {
    for attr in attrs {
        if !attr.path().is_ident("path") {
            continue;
        }
        if let Meta::NameValue(nv) = &attr.meta
            && let Expr::Lit(ExprLit {
                lit: Lit::Str(lit), ..
            }) = &nv.value
        {
            return Some(lit.value());
        }
    }
    None
}
