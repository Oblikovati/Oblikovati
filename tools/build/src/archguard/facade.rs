// SPDX-License-Identifier: GPL-2.0-only
//! Real `syn` AST facade inspector for Bounded-Context `src/lib.rs` crates.

use crate::{process::BuildResult, tree::read_text};
use std::path::Path;
use syn::{Attribute, Item, UseTree, Visibility};

pub(crate) fn check_facade_file(
    crate_name: &str,
    lib_rs: &Path,
    max_items: usize,
) -> BuildResult<Vec<String>> {
    let parsed = syn::parse_file(&read_text(lib_rs)?)
        .map_err(|error| format!("{}: syn parse failed: {error}", lib_rs.display()))?;
    let mut violations = Vec::new();
    let exported: usize = parsed
        .items
        .iter()
        .map(|item| count_facade_item(crate_name, lib_rs, item, &mut violations))
        .sum();
    if exported > max_items {
        let msg = format!("exports {exported} public items; ceiling is {max_items}");
        violations.push(format!("Facade {crate_name} ({}): {msg}", lib_rs.display()));
    }
    Ok(violations)
}

fn count_facade_item(
    crate_name: &str,
    lib_rs: &Path,
    item: &Item,
    violations: &mut Vec<String>,
) -> usize {
    match item {
        Item::Mod(m) if is_public(&m.vis) => {
            let msg = format!("unrestricted `pub mod {}`", m.ident);
            push_facade(violations, crate_name, lib_rs, &msg)
        }
        Item::ExternCrate(ec) if is_public(&ec.vis) => {
            let msg = format!("`pub extern crate {}`", ec.ident);
            push_facade(violations, crate_name, lib_rs, &msg)
        }
        Item::Use(u) if is_public(&u.vis) => {
            count_use_tree(crate_name, lib_rs, &u.tree, violations)
        }
        Item::Macro(m) => count_macro_item(crate_name, lib_rs, m, violations),
        other => usize::from(is_public_item(other)),
    }
}

fn push_facade(violations: &mut Vec<String>, crate_name: &str, lib_rs: &Path, msg: &str) -> usize {
    violations.push(format!(
        "Facade {crate_name} ({}): {msg} is forbidden",
        lib_rs.display()
    ));
    0
}

fn count_macro_item(
    crate_name: &str,
    lib_rs: &Path,
    item: &syn::ItemMacro,
    violations: &mut Vec<String>,
) -> usize {
    if has_macro_export(&item.attrs) {
        return 1;
    }
    if item.mac.path.is_ident("macro_rules") {
        return 0;
    }
    push_facade(
        violations,
        crate_name,
        lib_rs,
        "unannotated macro invocation in src/lib.rs",
    )
}

fn is_public_item(item: &Item) -> bool {
    match item {
        Item::Struct(i) => is_public(&i.vis),
        Item::Enum(i) => is_public(&i.vis),
        Item::Fn(i) => is_public(&i.vis),
        Item::Trait(i) => is_public(&i.vis),
        Item::Type(i) => is_public(&i.vis),
        Item::Const(i) => is_public(&i.vis),
        Item::Static(i) => is_public(&i.vis),
        Item::Union(i) => is_public(&i.vis),
        Item::TraitAlias(i) => is_public(&i.vis),
        _ => false,
    }
}

fn is_public(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

fn has_macro_export(attrs: &[Attribute]) -> bool {
    attrs
        .iter()
        .any(|attr| attr.path().is_ident("macro_export"))
}

fn count_use_tree(name: &str, lib: &Path, tree: &UseTree, out: &mut Vec<String>) -> usize {
    match tree {
        UseTree::Path(path) => count_use_tree(name, lib, &path.tree, out),
        UseTree::Name(_) | UseTree::Rename(_) => 1,
        UseTree::Glob(_) => {
            push_facade(out, name, lib, "wildcard glob re-export `pub use ...::*`");
            1
        }
        UseTree::Group(group) => group
            .items
            .iter()
            .map(|item| count_use_tree(name, lib, item, out))
            .sum(),
    }
}
