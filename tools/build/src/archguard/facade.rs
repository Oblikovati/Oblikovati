// SPDX-License-Identifier: GPL-2.0-only
//! Real `syn` AST facade inspector for Bounded-Context `src/lib.rs` crates.

use crate::{process::BuildResult, tree::read_text};
use std::path::Path;
use syn::{Attribute, Item, UseTree, Visibility};

struct FacadeCtx<'a> {
    crate_name: &'a str,
    lib_rs: &'a Path,
    allows_legacy_bridge: bool,
}

pub(crate) fn check_facade_file(
    crate_name: &str,
    lib_rs: &Path,
    max_items: usize,
    allows_legacy_bridge: bool,
) -> BuildResult<Vec<String>> {
    let parsed = syn::parse_file(&read_text(lib_rs)?)
        .map_err(|error| format!("{}: syn parse failed: {error}", lib_rs.display()))?;
    let ctx = FacadeCtx {
        crate_name,
        lib_rs,
        allows_legacy_bridge,
    };
    Ok(check_facade_items(&ctx, &parsed.items, max_items))
}

fn check_facade_items(ctx: &FacadeCtx<'_>, items: &[Item], max_items: usize) -> Vec<String> {
    let mut violations = Vec::new();
    let exported: usize = items
        .iter()
        .map(|i| count_facade_item(ctx, i, &mut violations))
        .sum();
    if exported > max_items {
        let msg = format!("exports {exported} public items; ceiling is {max_items}");
        violations.push(format!(
            "Facade {} ({}): {msg}",
            ctx.crate_name,
            ctx.lib_rs.display()
        ));
    }
    violations
}

fn count_facade_item(ctx: &FacadeCtx<'_>, item: &Item, v: &mut Vec<String>) -> usize {
    match item {
        Item::Mod(m) if is_public(&m.vis) => count_pub_mod(ctx, m, v),
        Item::ExternCrate(ec) if is_public(&ec.vis) => push_facade(
            v,
            ctx.crate_name,
            ctx.lib_rs,
            &format!("`pub extern crate {}`", ec.ident),
        ),
        Item::Use(u) if is_public(&u.vis) => count_use_tree(ctx.crate_name, ctx.lib_rs, &u.tree, v),
        Item::Macro(m) => count_macro_item(ctx.crate_name, ctx.lib_rs, m, v),
        other => usize::from(is_public_item(other)),
    }
}

fn count_pub_mod(ctx: &FacadeCtx<'_>, m: &syn::ItemMod, v: &mut Vec<String>) -> usize {
    if ctx.allows_legacy_bridge && is_hidden_legacy_mod(m) {
        return 0;
    }
    push_facade(
        v,
        ctx.crate_name,
        ctx.lib_rs,
        &format!("unrestricted `pub mod {}`", m.ident),
    )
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

fn is_hidden_legacy_mod(item: &syn::ItemMod) -> bool {
    item.ident == "legacy" && item.attrs.iter().any(is_doc_hidden_attr)
}

fn is_doc_hidden_attr(attr: &Attribute) -> bool {
    if !attr.path().is_ident("doc") {
        return false;
    }
    let mut hidden = false;
    let _ = attr.parse_nested_meta(|meta| {
        if meta.path.is_ident("hidden") {
            hidden = true;
        }
        Ok(())
    });
    hidden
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
