// SPDX-License-Identifier: GPL-2.0-only
//! Recursive `proc_macro2::TokenTree` scanner closing macro-body bypasses in `archguard`.

use crate::archguard::{
    ast::CrateAstSummary,
    ast_helpers::{WINDOWING_IDENTS, is_bare_epsilon, is_raw_wire_method_literal},
    rules::CrateRule,
};
use proc_macro2::{TokenStream, TokenTree};
use std::{collections::BTreeSet, path::Path};
use syn::Lit;

pub(crate) struct MacroScanCtx<'a> {
    pub(crate) crate_name: &'a str,
    pub(crate) file_path: &'a Path,
    pub(crate) rule: &'a CrateRule,
    pub(crate) local_mods: &'a BTreeSet<String>,
    pub(crate) summary: &'a mut CrateAstSummary,
    pub(crate) in_cfg_test: bool,
    pub(crate) in_const_item: bool,
}

pub(crate) fn scan_macro_tokens(tokens: TokenStream, ctx: &mut MacroScanCtx<'_>) {
    for tree in tokens {
        match tree {
            TokenTree::Group(group) => scan_macro_tokens(group.stream(), ctx),
            TokenTree::Ident(ident) => scan_macro_ident(&ident.to_string(), ctx),
            TokenTree::Literal(literal) => scan_macro_literal(literal, ctx),
            TokenTree::Punct(_) => {}
        }
    }
}

fn scan_macro_ident(ident: &str, ctx: &mut MacroScanCtx<'_>) {
    if ident == "NotApplicable" {
        ctx.summary.violations.push(format!(
            "NotApplicable {}: Surface::NotApplicable inside macro tokens is forbidden",
            ctx.file_path.display()
        ));
    }
    check_macro_forbidden_ident(ident, ctx);
    if !ctx.in_cfg_test && ident.starts_with("METHOD_") {
        ctx.summary.referenced_methods.insert(ident.to_owned());
    }
    if WINDOWING_IDENTS.contains(&ident) {
        ctx.summary.has_native_windowing = true;
    }
}

fn check_macro_forbidden_ident(ident: &str, ctx: &mut MacroScanCtx<'_>) {
    let is_local = ctx.local_mods.contains(ident);
    if ident.starts_with("martensite_") && !ctx.rule.allows_martensite && !is_local {
        ctx.summary.violations.push(format!(
            "AST import {}: {} references forbidden kernel `{ident}` inside macro",
            ctx.file_path.display(),
            ctx.crate_name
        ));
    }
    let forbidden_ui = matches!(ident, "imgui" | "imgui_sys" | "oblikovati_gui");
    if forbidden_ui && ctx.rule.forbids_imgui {
        ctx.summary.violations.push(format!(
            "AST import {}: {} references forbidden UI `{ident}` inside macro",
            ctx.file_path.display(),
            ctx.crate_name
        ));
    }
}

fn scan_macro_literal(literal: proc_macro2::Literal, ctx: &mut MacroScanCtx<'_>) {
    match Lit::new(literal) {
        Lit::Str(s) => check_macro_wire_str(&s.value(), ctx),
        Lit::Float(f) => check_macro_epsilon(&f, ctx),
        _ => {}
    }
}

fn check_macro_wire_str(value: &str, ctx: &mut MacroScanCtx<'_>) {
    if !ctx.rule.enforces_bc_strict() || ctx.in_cfg_test {
        return;
    }
    if is_raw_wire_method_literal(value) {
        ctx.summary.violations.push(format!(
            "WireMethod {}: raw wire literal {value:?} inside macro forbidden in {}",
            ctx.file_path.display(),
            ctx.crate_name
        ));
    }
}

fn check_macro_epsilon(lit: &syn::LitFloat, ctx: &mut MacroScanCtx<'_>) {
    if !ctx.rule.enforces_cad_precision() || ctx.in_cfg_test || ctx.in_const_item {
        return;
    }
    if is_bare_epsilon(lit) {
        ctx.summary.violations.push(format!(
            "Precision {}: bare epsilon `{}` inside macro forbidden in {}",
            ctx.file_path.display(),
            lit.base10_digits(),
            ctx.crate_name
        ));
    }
}
