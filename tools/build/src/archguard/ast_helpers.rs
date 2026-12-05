// SPDX-License-Identifier: GPL-2.0-only
//! Pure `syn` AST helpers and identifier/namespace tables for `archguard::ast`.

use syn::{Attribute, Expr, ExprLit, ExprStruct, Lit, Member, Path, Type, UseTree};

pub(crate) const WIRE_DISPATCH_FNS: &[&str] = &[
    "dispatch",
    "invoke",
    "call_wire",
    "register_wire",
    "register_method",
    "handle_wire",
    "handle_method",
];

const WIRE_NAMESPACES: &[&str] = &[
    "application",
    "assembly",
    "brep",
    "camera",
    "constraints",
    "documents",
    "drawing",
    "features",
    "materials",
    "parameters",
    "part",
    "selection",
    "sketch",
    "sketch3d",
    "surfacing",
    "view",
    "window",
];

pub(crate) const WINDOWING_IDENTS: &[&str] = &[
    "x11",
    "x11rb",
    "wayland",
    "wayland_client",
    "XOpenDisplay",
    "wl_display",
    "HWND",
    "NSView",
    "win32",
    "NativeX11",
    "NativeWaylandWindow",
    "WasmWindow",
    "AspectWindow",
];

pub(crate) fn collect_use_roots(tree: &UseTree, cb: &mut impl FnMut(&str)) {
    match tree {
        UseTree::Path(p) => cb(&p.ident.to_string()),
        UseTree::Name(n) => cb(&n.ident.to_string()),
        UseTree::Rename(r) => cb(&r.ident.to_string()),
        UseTree::Group(g) => g.items.iter().for_each(|i| collect_use_roots(i, cb)),
        UseTree::Glob(_) => {}
    }
}

pub(crate) fn collect_use_leaves(tree: &UseTree, cb: &mut impl FnMut(&str)) {
    match tree {
        UseTree::Path(p) => {
            cb(&p.ident.to_string());
            collect_use_leaves(&p.tree, cb);
        }
        UseTree::Name(n) => cb(&n.ident.to_string()),
        UseTree::Rename(r) => cb(&r.ident.to_string()),
        UseTree::Group(g) => g.items.iter().for_each(|i| collect_use_leaves(i, cb)),
        UseTree::Glob(_) => {}
    }
}

pub(crate) fn imports_not_applicable(tree: &UseTree) -> bool {
    match tree {
        UseTree::Path(p) => p.ident == "NotApplicable" || imports_not_applicable(&p.tree),
        UseTree::Name(n) => n.ident == "NotApplicable",
        UseTree::Rename(r) => r.ident == "NotApplicable",
        UseTree::Group(g) => g.items.iter().any(imports_not_applicable),
        UseTree::Glob(_) => false,
    }
}

pub(crate) fn has_cfg_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(is_cfg_test_attr)
}

fn is_cfg_test_attr(attr: &Attribute) -> bool {
    if !attr.path().is_ident("cfg") {
        return false;
    }
    let mut found = false;
    let _ = attr.parse_nested_meta(|meta| {
        if meta.path.is_ident("test") {
            found = true;
        }
        Ok(())
    });
    found
}

pub(crate) fn is_slice_trait(path: &Path) -> bool {
    path.segments
        .last()
        .is_some_and(|seg| seg.ident == "FeatureSlice" || seg.ident == "CommandSlice")
}

pub(crate) fn extract_type_ident(ty: &Type) -> Option<String> {
    let Type::Path(type_path) = ty else {
        return None;
    };
    type_path
        .path
        .segments
        .last()
        .map(|seg| seg.ident.to_string())
}

pub(crate) fn extract_slice_id(node: &ExprStruct) -> Option<String> {
    node.fields.iter().find_map(slice_id_from_field)
}

fn slice_id_from_field(field: &syn::FieldValue) -> Option<String> {
    let Member::Named(ident) = &field.member else {
        return None;
    };
    if ident != "id" && ident != "slice_id" {
        return None;
    }
    let Expr::Lit(ExprLit {
        lit: Lit::Str(lit), ..
    }) = &field.expr
    else {
        return None;
    };
    Some(lit.value())
}

pub(crate) fn is_not_applicable_callee(func: &Expr) -> bool {
    let Expr::Path(expr_path) = func else {
        return false;
    };
    expr_path
        .path
        .segments
        .last()
        .is_some_and(|seg| seg.ident == "NotApplicable")
}

pub(crate) fn is_bare_epsilon(lit: &syn::LitFloat) -> bool {
    lit.base10_parse::<f64>()
        .is_ok_and(|val| val > 0.0 && val <= 1e-5)
}

pub(crate) fn escapes_src(raw: &str) -> bool {
    raw.starts_with('/') || raw.starts_with('\\') || raw.split(['/', '\\']).any(|part| part == "..")
}

pub(crate) fn is_raw_wire_method_literal(value: &str) -> bool {
    let Some((ns, method)) = value.split_once('.') else {
        return false;
    };
    WIRE_NAMESPACES.contains(&ns)
        && !method.is_empty()
        && method
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.')
}
