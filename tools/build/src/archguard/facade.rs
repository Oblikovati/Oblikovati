// SPDX-License-Identifier: GPL-2.0-only
//! Real `syn` AST facade inspector for Bounded-Context `src/lib.rs` crates.

use crate::{archguard::rules::MAX_FACADE_ITEMS, process::BuildResult, tree::read_text};
use std::path::Path;
use syn::{Attribute, Item, UseTree, Visibility};

pub(crate) fn check_facade_file(crate_name: &str, lib_rs: &Path) -> BuildResult<Vec<String>> {
    let source = read_text(lib_rs)?;
    let parsed = syn::parse_file(&source)
        .map_err(|error| format!("{}: syn parse failed: {error}", lib_rs.display()))?;
    let mut violations = Vec::new();
    let mut exported = 0usize;
    for item in &parsed.items {
        match item {
            Item::Mod(item_mod) if is_public(&item_mod.vis) => {
                violations.push(format!(
                    "Facade {crate_name} ({}): unrestricted `pub mod {}` is forbidden on Bounded-Context facades",
                    lib_rs.display(),
                    item_mod.ident
                ));
            }
            Item::Use(item_use) if is_public(&item_use.vis) => {
                exported += count_use_tree(crate_name, lib_rs, &item_use.tree, &mut violations);
            }
            Item::Struct(i) if is_public(&i.vis) => exported += 1,
            Item::Enum(i) if is_public(&i.vis) => exported += 1,
            Item::Fn(i) if is_public(&i.vis) => exported += 1,
            Item::Trait(i) if is_public(&i.vis) => exported += 1,
            Item::Type(i) if is_public(&i.vis) => exported += 1,
            Item::Const(i) if is_public(&i.vis) => exported += 1,
            Item::Static(i) if is_public(&i.vis) => exported += 1,
            Item::Union(i) if is_public(&i.vis) => exported += 1,
            Item::TraitAlias(i) if is_public(&i.vis) => exported += 1,
            Item::Macro(i) if has_macro_export(&i.attrs) => exported += 1,
            _ => {}
        }
    }
    if exported > MAX_FACADE_ITEMS {
        violations.push(format!(
            "Facade {crate_name} ({}): exports {exported} public items; ceiling is {MAX_FACADE_ITEMS}",
            lib_rs.display()
        ));
    }
    Ok(violations)
}

fn is_public(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

fn has_macro_export(attrs: &[Attribute]) -> bool {
    attrs
        .iter()
        .any(|attr| attr.path().is_ident("macro_export"))
}

fn count_use_tree(
    crate_name: &str,
    lib_rs: &Path,
    tree: &UseTree,
    violations: &mut Vec<String>,
) -> usize {
    match tree {
        UseTree::Path(path) => count_use_tree(crate_name, lib_rs, &path.tree, violations),
        UseTree::Name(_) | UseTree::Rename(_) => 1,
        UseTree::Glob(_) => {
            violations.push(format!(
                "Facade {crate_name} ({}): wildcard glob re-export `pub use ...::*` is forbidden",
                lib_rs.display()
            ));
            1
        }
        UseTree::Group(group) => group
            .items
            .iter()
            .map(|item| count_use_tree(crate_name, lib_rs, item, violations))
            .sum(),
    }
}
