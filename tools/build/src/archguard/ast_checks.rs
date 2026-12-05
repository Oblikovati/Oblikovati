// SPDX-License-Identifier: GPL-2.0-only
//! Focused AST validation helper methods for `SourceVisitor`.

use crate::archguard::{
    ast::SourceVisitor,
    ast_helpers::{WINDOWING_IDENTS, escapes_src, is_bare_epsilon, is_raw_wire_method_literal},
    ast_macro::{MacroScanCtx, scan_macro_tokens},
    dag::NotApplicableEntry,
    rules::VALID_SURFACES,
};
use syn::{Attribute, Expr, ExprCall, ExprLit, Lit, Macro, Meta};

impl SourceVisitor<'_> {
    pub(super) fn record_crate_ident(&mut self, ident: &str, allow_local_mod: bool) {
        if matches!(ident, "crate" | "self" | "super" | "std" | "core" | "alloc") {
            return;
        }
        if allow_local_mod && self.local_mods.contains(ident) {
            return;
        }
        self.summary.referenced_crates.insert(ident.to_owned());
        self.check_forbidden_ident(ident);
    }

    fn check_forbidden_ident(&mut self, ident: &str) {
        if ident.starts_with("martensite_") && !self.rule.allows_martensite {
            self.summary.violations.push(format!(
                "AST import {}: {} references forbidden kernel crate `{ident}`",
                self.file_path.display(),
                self.crate_name
            ));
        }
        let ui_crate = matches!(ident, "imgui" | "imgui_sys" | "oblikovati_gui");
        if ui_crate && self.rule.forbids_imgui {
            self.summary.violations.push(format!(
                "AST import {}: {} references forbidden UI crate `{ident}`",
                self.file_path.display(),
                self.crate_name
            ));
        }
    }

    pub(super) fn record_ident_signals(&mut self, ident: &str) {
        if !self.in_cfg_test && ident.starts_with("METHOD_") {
            self.summary.referenced_methods.insert(ident.to_owned());
        }
        if WINDOWING_IDENTS.contains(&ident) {
            self.summary.has_native_windowing = true;
        }
    }

    pub(super) fn check_path_escape(&mut self, raw: &str, kind: &str) {
        if escapes_src(raw) {
            self.summary
                .path_escapes
                .push(format!("{}: {kind} = {raw:?}", self.file_path.display()));
        }
    }

    pub(super) fn check_not_applicable_call(&mut self, call: &ExprCall) {
        let Some(reason) = self.extract_not_applicable_reason(call) else {
            return;
        };
        let Some((slice, surface)) = self.require_slice_surface(&reason) else {
            return;
        };
        self.verify_not_applicable_allowlist(slice, surface, reason);
    }

    fn extract_not_applicable_reason(&mut self, call: &ExprCall) -> Option<String> {
        if call.args.len() != 1 {
            self.push_na("Surface::NotApplicable expects 1 inline string literal");
            return None;
        }
        let Some(Expr::Lit(ExprLit {
            lit: Lit::Str(lit), ..
        })) = call.args.first()
        else {
            self.push_na("non-literal Surface::NotApplicable argument is forbidden");
            return None;
        };
        Some(lit.value())
    }

    fn require_slice_surface(&mut self, reason: &str) -> Option<(String, String)> {
        let (Some(slice), Some(surface)) = (self.slice_ctx.clone(), self.surface_ctx.clone())
        else {
            self.push_na(&format!(
                "Surface::NotApplicable({reason:?}) requires explicit FeatureSlice/CommandSlice context"
            ));
            return None;
        };
        if !VALID_SURFACES.contains(&surface.as_str()) {
            self.push_na(&format!(
                "surface {surface:?} is not a valid FeatureSlice surface"
            ));
            return None;
        }
        Some((slice, surface))
    }

    fn verify_not_applicable_allowlist(&mut self, slice: String, surface: String, reason: String) {
        let key = NotApplicableEntry {
            crate_name: self.crate_name.to_owned(),
            slice,
            surface,
            reason,
        };
        if !self.allowlist.contains(&key) {
            self.push_na(&format!(
                "unapproved 4-tuple ({}, {}, {}, {:?})",
                key.crate_name, key.slice, key.surface, key.reason
            ));
        }
    }

    fn push_na(&mut self, detail: &str) {
        self.summary.violations.push(format!(
            "NotApplicable {}: {detail}",
            self.file_path.display()
        ));
    }

    pub(super) fn check_raw_wire_args<'b>(&mut self, args: impl Iterator<Item = &'b Expr>) {
        if !self.rule.enforces_bc_strict() || self.in_cfg_test {
            return;
        }
        for arg in args {
            self.check_wire_expr(arg);
        }
    }

    fn check_wire_expr(&mut self, expr: &Expr) {
        let Expr::Lit(ExprLit {
            lit: Lit::Str(lit), ..
        }) = expr
        else {
            return;
        };
        if is_raw_wire_method_literal(&lit.value()) {
            self.summary.violations.push(format!(
                "WireMethod {}: raw wire literal {:?} forbidden in {}; use oblikovati_api::wire::METHOD_*",
                self.file_path.display(),
                lit.value(),
                self.crate_name
            ));
        }
    }

    pub(super) fn check_wire_surface_lit(&mut self, node: &ExprLit) {
        if !self.rule.enforces_bc_strict()
            || self.in_cfg_test
            || self.surface_ctx.as_deref() != Some("wire_handler")
        {
            return;
        }
        if let Lit::Str(lit) = &node.lit
            && is_raw_wire_method_literal(&lit.value())
        {
            self.summary.violations.push(format!(
                "WireMethod {}: raw wire literal {:?} on wire_handler forbidden in {}",
                self.file_path.display(),
                lit.value(),
                self.crate_name
            ));
        }
    }

    pub(super) fn check_bare_epsilon_lit(&mut self, node: &ExprLit) {
        if !self.rule.enforces_cad_precision() || self.in_cfg_test || self.in_const_item {
            return;
        }
        if let Lit::Float(lit) = &node.lit
            && is_bare_epsilon(lit)
        {
            self.summary.violations.push(format!(
                "Precision {}: bare floating-point epsilon `{}` forbidden in {}",
                self.file_path.display(),
                lit.base10_digits(),
                self.crate_name
            ));
        }
    }

    pub(super) fn check_attr_path_escape(&mut self, attr: &Attribute) {
        if attr.path().is_ident("path") {
            self.check_direct_path_attr(attr);
        } else if attr.path().is_ident("cfg_attr") {
            self.check_cfg_attr_path(attr);
        }
    }

    fn check_direct_path_attr(&mut self, attr: &Attribute) {
        let Meta::NameValue(nv) = &attr.meta else {
            return;
        };
        if let Expr::Lit(ExprLit {
            lit: Lit::Str(lit), ..
        }) = &nv.value
        {
            self.check_path_escape(&lit.value(), "#[path]");
        }
    }

    fn check_cfg_attr_path(&mut self, attr: &Attribute) {
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("path") {
                let lit: syn::LitStr = meta.value()?.parse()?;
                self.check_path_escape(&lit.value(), "#[cfg_attr(..., path)]");
            }
            Ok(())
        });
    }

    pub(super) fn scan_non_include_macro(&mut self, mac: &Macro) {
        let mut ctx = MacroScanCtx {
            crate_name: self.crate_name,
            file_path: self.file_path,
            rule: self.rule,
            local_mods: &self.local_mods,
            summary: self.summary,
            in_cfg_test: self.in_cfg_test,
            in_const_item: self.in_const_item,
        };
        scan_macro_tokens(mac.tokens.clone(), &mut ctx);
    }

    pub(super) fn check_path_not_applicable(&mut self, path: &syn::Path) {
        if path
            .segments
            .last()
            .is_some_and(|s| s.ident == "NotApplicable")
        {
            self.push_na("unvalidated NotApplicable path reference is forbidden");
        }
    }

    pub(super) fn check_include_macro(&mut self, mac: &Macro) {
        match syn::parse2::<syn::LitStr>(mac.tokens.clone()) {
            Ok(lit) => self.check_path_escape(&lit.value(), "include!"),
            Err(_) => self.summary.path_escapes.push(format!(
                "{}: non-literal include!(...) is forbidden",
                self.file_path.display()
            )),
        }
    }
}
