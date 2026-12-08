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
    "addins",
    "analysis",
    "appearances",
    "application",
    "assembly",
    "assemblyConstraints",
    "assemblyDrive",
    "assemblyFeatures",
    "assemblyJoints",
    "attributes",
    "balloonTip",
    "body",
    "brep",
    "browser",
    "camera",
    "clientApps",
    "clientGraphics",
    "collections",
    "colorSchemes",
    "commandLine",
    "commands",
    "constraints",
    "contactSets",
    "contactSolver",
    "designReps",
    "dialogs",
    "display",
    "dockableWindows",
    "document",
    "documents",
    "drawing",
    "drawingAnnotations",
    "drawingDimensions",
    "drawingSketches",
    "drawingStyles",
    "drawingViews",
    "dsJoints",
    "environment",
    "errors",
    "export",
    "face",
    "features",
    "files",
    "flatPattern",
    "fonts",
    "freeform",
    "graphicsNode",
    "help",
    "import",
    "inspect",
    "interaction",
    "interactionGraphics",
    "interference",
    "keymap",
    "language",
    "lighting",
    "lodReps",
    "logs",
    "manipulators",
    "materials",
    "miniToolbar",
    "model",
    "modelStates",
    "options",
    "parameters",
    "part",
    "partDesignViews",
    "pointClouds",
    "positionalReps",
    "progress",
    "prompts",
    "ribbon",
    "scripts",
    "selection",
    "sheetMetal",
    "sketch",
    "sketch3d",
    "status",
    "styles",
    "surfacing",
    "symmetry",
    "taskPanel",
    "theme",
    "threads",
    "transaction",
    "triad",
    "ui",
    "units",
    "view",
    "viewport",
    "views",
    "window",
    "windows",
    "wire",
    "workAxes",
    "workFeatures",
    "workPlanes",
    "workPoints",
    "workSurfaces",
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

/// Detect `oblikovati_*::legacy` imports inside a `use` tree.
pub(crate) fn use_legacy_bridge_target(tree: &UseTree) -> Option<String> {
    let UseTree::Path(root) = tree else {
        return None;
    };
    let crate_ident = root.ident.to_string();
    if !crate_ident.starts_with("oblikovati_") {
        return None;
    }
    use_tree_mentions_legacy(&root.tree).then_some(crate_ident)
}

fn use_tree_mentions_legacy(tree: &UseTree) -> bool {
    match tree {
        UseTree::Path(p) => p.ident == "legacy" || use_tree_mentions_legacy(&p.tree),
        UseTree::Name(n) => n.ident == "legacy",
        UseTree::Rename(r) => r.ident == "legacy",
        UseTree::Group(g) => g.items.iter().any(use_tree_mentions_legacy),
        UseTree::Glob(_) => false,
    }
}

/// Detect `oblikovati_*::legacy::...` references in an expression or type path.
pub(crate) fn path_legacy_bridge_target(path: &Path) -> Option<String> {
    let first = path.segments.first()?.ident.to_string();
    if !first.starts_with("oblikovati_") {
        return None;
    }
    let has_legacy = path.segments.iter().skip(1).any(|s| s.ident == "legacy");
    has_legacy.then_some(first)
}
