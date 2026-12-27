// SPDX-License-Identifier: GPL-2.0-only
//! Real `syn` AST inspection for imports, path escapes, 4-tuple allowlists,
//! inline test blocks, raw wire strings, and bare numerical epsilons.

use crate::{
    archguard::{
        ast_helpers::{
            WIRE_DISPATCH_FNS, collect_use_leaves, collect_use_roots, extract_slice_id,
            extract_type_ident, has_cfg_test, imports_not_applicable, is_not_applicable_callee,
            is_raw_wire_method_literal, is_slice_trait, path_legacy_bridge_target,
            use_legacy_bridge_target,
        },
        dag::NotApplicableEntry,
        facade::{check_facade_file, check_no_pub_test_mods},
        function_limits::{FunctionCensus, is_test_function},
        rules::CrateRule,
    },
    process::BuildResult,
    tree::read_text,
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};
use syn::{
    Attribute, Expr, ExprCall, ExprLit, ExprMethodCall, ExprStruct, ImplItemFn, Item, ItemConst,
    ItemFn, ItemImpl, ItemMod, ItemStatic, Lit, Macro, Member, Pat,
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
    pub(crate) functions: FunctionCensus,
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
    check_bc_facade(crate_name, src_dir, rule, &mut summary)?;
    for file_path in collect_rust_files(src_dir)? {
        inspect_file(
            crate_name,
            src_dir,
            &file_path,
            rule,
            allowlist,
            &mut summary,
        )?;
    }
    Ok(summary)
}

fn check_bc_facade(
    crate_name: &str,
    src_dir: &Path,
    rule: &CrateRule,
    summary: &mut CrateAstSummary,
) -> BuildResult<()> {
    let lib_rs = src_dir.join("lib.rs");
    if !lib_rs.is_file() {
        return Ok(());
    }
    let issues = if rule.enforces_bc_strict() {
        check_facade_file(crate_name, &lib_rs, rule.max_facade_items)?
    } else {
        check_no_pub_test_mods(crate_name, &lib_rs)?
    };
    summary.violations.extend(issues);
    Ok(())
}

fn collect_rust_files(dir: &Path) -> BuildResult<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in WalkDir::new(dir) {
        let entry = entry.map_err(|error| format!("walk {}: {error}", dir.display()))?;
        let is_rs =
            entry.file_type().is_file() && entry.path().extension().is_some_and(|ext| ext == "rs");
        if is_rs {
            files.push(entry.into_path());
        }
    }
    files.sort();
    Ok(files)
}

fn inspect_file(
    crate_name: &str,
    src_dir: &Path,
    file_path: &Path,
    rule: &CrateRule,
    allowlist: &BTreeSet<NotApplicableEntry>,
    summary: &mut CrateAstSummary,
) -> BuildResult<()> {
    let parsed = syn::parse_file(&read_text(file_path)?)
        .map_err(|error| format!("{}: syn parse failed: {error}", file_path.display()))?;
    let mut visitor = SourceVisitor::new(
        crate_name, src_dir, file_path, rule, allowlist, &parsed, summary,
    );
    visitor.visit_file(&parsed);
    Ok(())
}

fn collect_local_mods(parsed: &syn::File) -> BTreeSet<String> {
    parsed
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Mod(item_mod) => Some(item_mod.ident.to_string()),
            _ => None,
        })
        .collect()
}

pub(super) struct SourceVisitor<'a> {
    pub(super) crate_name: &'a str,
    pub(super) file_path: &'a Path,
    pub(super) rule: &'a CrateRule,
    pub(super) allowlist: &'a BTreeSet<NotApplicableEntry>,
    pub(super) local_mods: BTreeSet<String>,
    pub(super) summary: &'a mut CrateAstSummary,
    pub(super) in_cfg_test: bool,
    pub(super) in_const_item: bool,
    pub(super) in_pat: bool,
    pub(super) slice_ctx: Option<String>,
    pub(super) surface_ctx: Option<String>,
}

impl<'a> SourceVisitor<'a> {
    fn new(
        crate_name: &'a str,
        src_dir: &'a Path,
        file_path: &'a Path,
        rule: &'a CrateRule,
        allowlist: &'a BTreeSet<NotApplicableEntry>,
        parsed: &syn::File,
        summary: &'a mut CrateAstSummary,
    ) -> Self {
        Self {
            crate_name,
            file_path,
            rule,
            allowlist,
            local_mods: collect_local_mods(parsed),
            summary,
            in_cfg_test: crate::coverage::is_test_source(src_dir, file_path),
            in_const_item: false,
            in_pat: false,
            slice_ctx: None,
            surface_ctx: None,
        }
    }

    fn count_function(
        &mut self,
        attributes: (&[Attribute], &syn::Visibility),
        code: (&syn::Signature, &syn::Block),
    ) {
        if !self.in_cfg_test {
            let functions = &mut self.summary.functions;
            functions.record(self.file_path, attributes, code);
        }
    }

    fn check_legacy_bridge(&mut self, target: Option<String>, verb: &str) {
        if let Some(target) = target {
            self.summary.violations.push(format!(
                "LegacyBridge {}: {} must not {verb} `{target}::legacy`",
                self.file_path.display(),
                self.crate_name
            ));
        }
    }
}

impl<'ast> Visit<'ast> for SourceVisitor<'_> {
    fn visit_attribute(&mut self, attr: &'ast Attribute) {
        self.check_attr_path_escape(attr);
        visit::visit_attribute(self, attr);
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        if mac
            .path
            .segments
            .last()
            .is_some_and(|s| s.ident == "include")
        {
            self.check_include_macro(mac);
        } else {
            self.scan_non_include_macro(mac);
        }
        visit::visit_macro(self, mac);
    }

    fn visit_item_extern_crate(&mut self, node: &'ast syn::ItemExternCrate) {
        self.record_crate_ident(&node.ident.to_string(), false);
        visit::visit_item_extern_crate(self, node);
    }

    fn visit_item_use(&mut self, node: &'ast syn::ItemUse) {
        if imports_not_applicable(&node.tree) {
            self.summary.violations.push(format!(
                "NotApplicable {}: direct import/alias of NotApplicable is forbidden",
                self.file_path.display()
            ));
        }
        self.check_legacy_bridge(use_legacy_bridge_target(&node.tree), "import");
        let allow_local = node.leading_colon.is_none();
        collect_use_roots(&node.tree, &mut |r| self.record_crate_ident(r, allow_local));
        collect_use_leaves(&node.tree, &mut |leaf| self.record_ident_signals(leaf));
        visit::visit_item_use(self, node);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if !self.in_pat {
            self.check_path_not_applicable(path);
        }
        self.check_legacy_bridge(path_legacy_bridge_target(path), "reference");
        if (path.segments.len() >= 2 || path.leading_colon.is_some())
            && let Some(first) = path.segments.first()
        {
            self.record_crate_ident(&first.ident.to_string(), path.leading_colon.is_none());
        }
        for seg in &path.segments {
            self.record_ident_signals(&seg.ident.to_string());
        }
        visit::visit_path(self, path);
    }

    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        let prev = self.in_cfg_test;
        let is_test = has_cfg_test(&node.attrs);
        self.in_cfg_test = prev || is_test;
        let forbids_inline = self.rule.enforces_bc_strict()
            || is_strict_declarative_or_runtime(self.crate_name, self.file_path);
        if is_test && forbids_inline && node.content.is_some() {
            self.summary.violations.push(format!(
                "InlineCfgTest {}: inline #[cfg(test)] mod {} body forbidden in Bounded Context, declarative UI, or host runtime",
                self.file_path.display(),
                node.ident
            ));
        }
        visit::visit_item_mod(self, node);
        self.in_cfg_test = prev;
    }

    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        let prev = self.in_cfg_test;
        self.in_cfg_test = prev || is_test_function(&node.attrs);
        self.count_function((&node.attrs, &node.vis), (&node.sig, &node.block));
        visit::visit_item_fn(self, node);
        self.in_cfg_test = prev;
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        let prev_test = self.in_cfg_test;
        let prev_slice = self.slice_ctx.clone();
        self.in_cfg_test = prev_test || has_cfg_test(&node.attrs);
        if let Some((trait_path, _)) = &node.trait_
            && is_slice_trait(trait_path)
        {
            self.slice_ctx = extract_type_ident(&node.self_ty);
        }
        visit::visit_item_impl(self, node);
        self.in_cfg_test = prev_test;
        self.slice_ctx = prev_slice;
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        let prev_test = self.in_cfg_test;
        let prev_surface = self.surface_ctx.clone();
        self.in_cfg_test = prev_test || has_cfg_test(&node.attrs);
        self.count_function((&node.attrs, &node.vis), (&node.sig, &node.block));
        self.surface_ctx = Some(node.sig.ident.to_string());
        visit::visit_impl_item_fn(self, node);
        self.in_cfg_test = prev_test;
        self.surface_ctx = prev_surface;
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
        let prev = (self.slice_ctx.clone(), self.surface_ctx.clone());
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
        (self.slice_ctx, self.surface_ctx) = prev;
    }

    fn visit_expr_call(&mut self, node: &'ast ExprCall) {
        if is_not_applicable_callee(&node.func) {
            self.check_not_applicable_call(node);
            node.args.iter().for_each(|arg| self.visit_expr(arg));
            return;
        }
        if let Expr::Path(ep) = node.func.as_ref()
            && ep
                .path
                .segments
                .last()
                .is_some_and(|s| WIRE_DISPATCH_FNS.contains(&s.ident.to_string().as_str()))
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
        if self.rule.enforces_bc_strict()
            && !self.in_cfg_test
            && let Pat::Lit(pat_lit) = node
            && let Lit::Str(lit) = &pat_lit.lit
            && is_raw_wire_method_literal(&lit.value())
        {
            self.summary.violations.push(format!(
                "WireMethod {}: match on raw wire literal {:?} forbidden in {}",
                self.file_path.display(),
                lit.value(),
                self.crate_name
            ));
        }
        let prev = self.in_pat;
        self.in_pat = true;
        visit::visit_pat(self, node);
        self.in_pat = prev;
    }

    fn visit_expr(&mut self, node: &'ast Expr) {
        let prev = self.in_pat;
        self.in_pat = false;
        visit::visit_expr(self, node);
        self.in_pat = prev;
    }

    fn visit_expr_lit(&mut self, node: &'ast ExprLit) {
        self.check_wire_surface_lit(node);
        self.check_bare_epsilon_lit(node);
        visit::visit_expr_lit(self, node);
    }
}

fn is_strict_declarative_or_runtime(crate_name: &str, file_path: &Path) -> bool {
    let subdir = match crate_name {
        "oblikovati-gui" => "declarative",
        "oblikovati-head" => "runtime",
        _ => return false,
    };
    file_path
        .components()
        .any(|component| component.as_os_str() == subdir)
}
