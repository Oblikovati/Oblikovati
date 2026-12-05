// SPDX-License-Identifier: GPL-2.0-only
//! Real `syn` AST inspection for imports, path escapes, 4-tuple allowlists,
//! raw wire strings, and bare numerical epsilons.

use crate::{
    archguard::{
        ast_helpers::{
            WINDOWING_IDENTS, WIRE_DISPATCH_FNS, collect_use_leaves, collect_use_roots,
            escapes_src, extract_slice_id, has_cfg_test, is_not_applicable_callee,
            is_raw_wire_method_literal,
        },
        dag::NotApplicableEntry,
        facade::check_facade_file,
        rules::{CrateRule, VALID_SURFACES},
    },
    process::BuildResult,
    tree::read_text,
};
use std::{collections::BTreeSet, path::Path};
use syn::{
    Attribute, Expr, ExprCall, ExprLit, ExprMethodCall, ExprStruct, Item, ItemConst, ItemFn,
    ItemImpl, ItemMod, ItemStatic, Lit, Macro, Member, Meta, Pat,
    visit::{self, Visit},
};
use walkdir::WalkDir;

#[derive(Debug, Default)]
pub(crate) struct CrateAstSummary {
    pub(crate) path_escapes: Vec<String>,
    pub(crate) referenced_crates: BTreeSet<String>,
    pub(crate) referenced_methods: BTreeSet<String>,
    pub(crate) has_native_windowing: bool,
    pub(crate) violations: Vec<String>,
}

pub(crate) fn inspect_crate_sources(
    crate_name: &str,
    src_dir: &Path,
    rule: &CrateRule,
    allowlist: &BTreeSet<NotApplicableEntry>,
) -> BuildResult<CrateAstSummary> {
    let mut summary = CrateAstSummary::default();
    if !src_dir.is_dir() {
        return Ok(summary);
    }
    if rule.is_bounded_context {
        let lib_rs = src_dir.join("lib.rs");
        if lib_rs.is_file() {
            summary
                .violations
                .extend(check_facade_file(crate_name, &lib_rs)?);
        }
    }
    let mut files = Vec::new();
    for entry in WalkDir::new(src_dir) {
        let entry = entry.map_err(|error| format!("walk {}: {error}", src_dir.display()))?;
        if entry.file_type().is_file() && entry.path().extension().is_some_and(|ext| ext == "rs") {
            files.push(entry.into_path());
        }
    }
    files.sort();
    for file_path in files {
        inspect_file(crate_name, &file_path, rule, allowlist, &mut summary)?;
    }
    Ok(summary)
}

fn inspect_file(
    crate_name: &str,
    file_path: &Path,
    rule: &CrateRule,
    allowlist: &BTreeSet<NotApplicableEntry>,
    summary: &mut CrateAstSummary,
) -> BuildResult<()> {
    let source = read_text(file_path)?;
    let parsed = syn::parse_file(&source)
        .map_err(|error| format!("{}: syn parse failed: {error}", file_path.display()))?;
    let local_mods: BTreeSet<String> = parsed
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Mod(item_mod) => Some(item_mod.ident.to_string()),
            _ => None,
        })
        .collect();
    let is_test_file =
        crate::coverage::is_test_source(file_path.parent().unwrap_or(file_path), file_path);
    let mut visitor = SourceVisitor {
        crate_name,
        file_path,
        rule,
        allowlist,
        local_mods,
        summary,
        in_cfg_test: is_test_file,
        in_const_item: false,
        slice_ctx: None,
        surface_ctx: None,
    };
    visitor.visit_file(&parsed);
    Ok(())
}

struct SourceVisitor<'a> {
    crate_name: &'a str,
    file_path: &'a Path,
    rule: &'a CrateRule,
    allowlist: &'a BTreeSet<NotApplicableEntry>,
    local_mods: BTreeSet<String>,
    summary: &'a mut CrateAstSummary,
    in_cfg_test: bool,
    in_const_item: bool,
    slice_ctx: Option<String>,
    surface_ctx: Option<String>,
}

impl<'a> SourceVisitor<'a> {
    fn record_crate_ident(&mut self, ident: &str, allow_local_mod: bool) {
        if matches!(ident, "crate" | "self" | "super" | "std" | "core" | "alloc") {
            return;
        }
        if allow_local_mod && self.local_mods.contains(ident) {
            return;
        }
        self.summary.referenced_crates.insert(ident.to_owned());
        if ident.starts_with("martensite_") && !self.rule.allows_martensite {
            self.summary.violations.push(format!(
                "AST import {}: {} references forbidden kernel crate `{ident}`",
                self.file_path.display(),
                self.crate_name
            ));
        }
        if (ident == "imgui" || ident == "imgui_sys") && self.rule.forbids_imgui {
            self.summary.violations.push(format!(
                "AST import {}: {} references forbidden UI crate `{ident}`",
                self.file_path.display(),
                self.crate_name
            ));
        }
    }

    fn record_ident_signals(&mut self, ident: &str) {
        if ident.starts_with("METHOD_") {
            self.summary.referenced_methods.insert(ident.to_owned());
        }
        if WINDOWING_IDENTS.contains(&ident) {
            self.summary.has_native_windowing = true;
        }
    }

    fn check_path_escape(&mut self, raw: &str, kind: &str) {
        if escapes_src(raw) {
            self.summary
                .path_escapes
                .push(format!("{}: {kind} = {raw:?}", self.file_path.display()));
        }
    }

    fn check_not_applicable_call(&mut self, call: &ExprCall) {
        if !is_not_applicable_callee(&call.func, self.surface_ctx.as_deref()) {
            return;
        }
        if call.args.len() != 1 {
            self.summary.violations.push(format!(
                "NotApplicable {}: Surface::NotApplicable expects 1 inline string literal argument",
                self.file_path.display()
            ));
            return;
        }
        let reason = match call.args.first() {
            Some(Expr::Lit(ExprLit {
                lit: Lit::Str(lit), ..
            })) => lit.value(),
            _ => {
                self.summary.violations.push(format!(
                    "NotApplicable {}: non-literal Surface::NotApplicable argument is forbidden",
                    self.file_path.display()
                ));
                return;
            }
        };
        let (Some(slice), Some(surface)) = (self.slice_ctx.clone(), self.surface_ctx.clone())
        else {
            self.summary.violations.push(format!(
                "NotApplicable {}: Surface::NotApplicable({reason:?}) requires explicit `id` and surface field",
                self.file_path.display()
            ));
            return;
        };
        if !VALID_SURFACES.contains(&surface.as_str()) {
            self.summary.violations.push(format!(
                "NotApplicable {}: surface field {surface:?} is not a valid FeatureSlice surface",
                self.file_path.display()
            ));
            return;
        }
        let key = NotApplicableEntry {
            crate_name: self.crate_name.to_owned(),
            slice: slice.clone(),
            surface: surface.clone(),
            reason: reason.clone(),
        };
        if !self.allowlist.contains(&key) {
            self.summary.violations.push(format!(
                "NotApplicable {}: unapproved 4-tuple ({}, {}, {}, {:?})",
                self.file_path.display(),
                self.crate_name,
                slice,
                surface,
                reason
            ));
        }
    }

    fn check_raw_wire_args<'b>(&mut self, args: impl Iterator<Item = &'b Expr>) {
        if !self.rule.is_bounded_context || self.in_cfg_test {
            return;
        }
        for arg in args {
            if let Expr::Lit(ExprLit {
                lit: Lit::Str(lit), ..
            }) = arg
            {
                let value = lit.value();
                if is_raw_wire_method_literal(&value) {
                    self.summary.violations.push(format!(
                        "WireMethod {}: raw wire literal {value:?} forbidden in {}; use oblikovati_api::wire::METHOD_*",
                        self.file_path.display(),
                        self.crate_name
                    ));
                }
            }
        }
    }
}

impl<'ast> Visit<'ast> for SourceVisitor<'_> {
    fn visit_attribute(&mut self, attr: &'ast Attribute) {
        if attr.path().is_ident("path") {
            if let Meta::NameValue(nv) = &attr.meta
                && let Expr::Lit(ExprLit {
                    lit: Lit::Str(lit), ..
                }) = &nv.value
            {
                self.check_path_escape(&lit.value(), "#[path]");
            }
        } else if attr.path().is_ident("cfg_attr") {
            let _ = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("path") {
                    let value = meta.value()?;
                    let lit: syn::LitStr = value.parse()?;
                    self.check_path_escape(&lit.value(), "#[cfg_attr(..., path)]");
                }
                Ok(())
            });
        }
        visit::visit_attribute(self, attr);
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        if mac
            .path
            .segments
            .last()
            .is_some_and(|seg| seg.ident == "include")
        {
            match syn::parse2::<syn::LitStr>(mac.tokens.clone()) {
                Ok(lit) => self.check_path_escape(&lit.value(), "include!"),
                Err(_) => self.summary.path_escapes.push(format!(
                    "{}: non-literal include!(...) is forbidden",
                    self.file_path.display()
                )),
            }
        }
        visit::visit_macro(self, mac);
    }

    fn visit_item_extern_crate(&mut self, node: &'ast syn::ItemExternCrate) {
        self.record_crate_ident(&node.ident.to_string(), false);
        visit::visit_item_extern_crate(self, node);
    }

    fn visit_item_use(&mut self, node: &'ast syn::ItemUse) {
        let allow_local = node.leading_colon.is_none();
        collect_use_roots(&node.tree, &mut |root| {
            self.record_crate_ident(root, allow_local)
        });
        collect_use_leaves(&node.tree, &mut |leaf| self.record_ident_signals(leaf));
        visit::visit_item_use(self, node);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if (path.segments.len() >= 2 || path.leading_colon.is_some())
            && let Some(first) = path.segments.first()
        {
            self.record_crate_ident(&first.ident.to_string(), path.leading_colon.is_none());
        }
        for segment in &path.segments {
            self.record_ident_signals(&segment.ident.to_string());
        }
        visit::visit_path(self, path);
    }

    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        let prev = self.in_cfg_test;
        if has_cfg_test(&node.attrs) {
            self.in_cfg_test = true;
        }
        visit::visit_item_mod(self, node);
        self.in_cfg_test = prev;
    }

    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        let prev = self.in_cfg_test;
        if has_cfg_test(&node.attrs) {
            self.in_cfg_test = true;
        }
        visit::visit_item_fn(self, node);
        self.in_cfg_test = prev;
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        let prev = self.in_cfg_test;
        if has_cfg_test(&node.attrs) {
            self.in_cfg_test = true;
        }
        visit::visit_item_impl(self, node);
        self.in_cfg_test = prev;
    }

    fn visit_item_const(&mut self, node: &'ast ItemConst) {
        let prev = self.in_const_item;
        self.in_const_item = true;
        visit::visit_item_const(self, node);
        self.in_const_item = prev;
    }

    fn visit_item_static(&mut self, node: &'ast ItemStatic) {
        let prev = self.in_const_item;
        self.in_const_item = true;
        visit::visit_item_static(self, node);
        self.in_const_item = prev;
    }

    fn visit_expr_struct(&mut self, node: &'ast ExprStruct) {
        let prev_slice = self.slice_ctx.clone();
        let prev_surface = self.surface_ctx.clone();
        if let Some(id) = extract_slice_id(node) {
            self.slice_ctx = Some(id);
        }
        for field in &node.fields {
            self.surface_ctx = match &field.member {
                Member::Named(ident) => Some(ident.to_string()),
                Member::Unnamed(_) => None,
            };
            self.visit_expr(&field.expr);
        }
        if let Some(rest) = &node.rest {
            self.surface_ctx = None;
            self.visit_expr(rest);
        }
        self.slice_ctx = prev_slice;
        self.surface_ctx = prev_surface;
    }

    fn visit_expr_call(&mut self, node: &'ast ExprCall) {
        self.check_not_applicable_call(node);
        if let Expr::Path(expr_path) = node.func.as_ref()
            && expr_path
                .path
                .segments
                .last()
                .is_some_and(|seg| WIRE_DISPATCH_FNS.contains(&seg.ident.to_string().as_str()))
        {
            self.check_raw_wire_args(node.args.iter());
        }
        visit::visit_expr_call(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast ExprMethodCall) {
        if WIRE_DISPATCH_FNS.contains(&node.method.to_string().as_str()) {
            self.check_raw_wire_args(node.args.iter());
        }
        visit::visit_expr_method_call(self, node);
    }

    fn visit_pat(&mut self, node: &'ast Pat) {
        if self.rule.is_bounded_context
            && !self.in_cfg_test
            && let Pat::Lit(pat_lit) = node
            && let Lit::Str(lit) = &pat_lit.lit
            && is_raw_wire_method_literal(&lit.value())
        {
            self.summary.violations.push(format!(
                "WireMethod {}: match on raw wire literal {:?} forbidden in {}; use oblikovati_api::wire::METHOD_*",
                self.file_path.display(),
                lit.value(),
                self.crate_name
            ));
        }
        visit::visit_pat(self, node);
    }

    fn visit_expr_lit(&mut self, node: &'ast ExprLit) {
        if self.rule.is_bounded_context
            && !self.in_cfg_test
            && self.surface_ctx.as_deref() == Some("api_wire")
            && let Lit::Str(lit) = &node.lit
            && is_raw_wire_method_literal(&lit.value())
        {
            self.summary.violations.push(format!(
                "WireMethod {}: raw wire literal {:?} on api_wire in {}; use oblikovati_api::wire::METHOD_*",
                self.file_path.display(),
                lit.value(),
                self.crate_name
            ));
        }
        if self.rule.is_cad_bounded_context
            && !self.in_cfg_test
            && !self.in_const_item
            && let Lit::Float(lit) = &node.lit
            && let Ok(val) = lit.base10_parse::<f64>()
            && val > 0.0
            && val <= 1e-5
        {
            self.summary.violations.push(format!(
                "Precision {}: bare floating-point epsilon literal `{}` forbidden in {}",
                self.file_path.display(),
                lit.base10_digits(),
                self.crate_name
            ));
        }
        visit::visit_expr_lit(self, node);
    }
}
