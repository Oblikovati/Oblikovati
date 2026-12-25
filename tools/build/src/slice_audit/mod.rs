// SPDX-License-Identifier: GPL-2.0-only
//! Vertical-slice, `ShortcutChord`, and script-docs audit (`cargo xtask slice-audit`).

use crate::{
    coverage::is_test_source,
    process::{BuildResult, Runner},
    script_docs,
    tree::{read_text, source_files},
};
use std::path::Path;
use syn::{
    Attribute, Expr, ExprCall, ExprLit, ExprMatch, FieldValue, ImplItem, ItemImpl, Lit, Pat,
    visit::{self, Visit},
};

const COMMAND_SLICE_METHODS: &[&str] = &[
    "command_descriptor",
    "bindable_operations",
    "command_bar_grammar",
    "ui_panel_spec",
    "start_tool",
    "wire_handler",
];
const FEATURE_SLICE_METHODS: &[&str] = &["codec", "evaluate"];

/// Run `cargo xtask slice-audit`: verify slice completeness, `ShortcutChord` rules, and script docs.
pub(crate) fn run(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    audit_crate_sources(root)?;
    script_docs::check(root, runner)
}

/// Scan `crates/` non-test Rust files for `CommandSlice`/`FeatureSlice` and `ShortcutChord` rules.
pub(crate) fn audit_crate_sources(root: &Path) -> BuildResult<()> {
    let mut visitor = SliceAuditVisitor::default();
    scan_workspace_crates(&root.join("crates"), &mut visitor)?;
    if visitor.command_slices == 0 || visitor.feature_slices == 0 {
        visitor.violations.push(format!(
            "slice coverage: found {} CommandSlice and {} FeatureSlice impl(s); expected >= 1 each",
            visitor.command_slices, visitor.feature_slices
        ));
    }
    report_audit(&visitor)
}

fn scan_workspace_crates(crates_dir: &Path, visitor: &mut SliceAuditVisitor) -> BuildResult<()> {
    if !crates_dir.is_dir() {
        return Ok(());
    }
    for path in source_files(crates_dir)? {
        if path.extension().is_some_and(|e| e == "rs") && !is_test_source(crates_dir, &path) {
            visitor.scan_file(&path)?;
        }
    }
    Ok(())
}

fn report_audit(visitor: &SliceAuditVisitor) -> BuildResult<()> {
    if visitor.violations.is_empty() {
        println!(
            "Slice audit passed ({} CommandSlice, {} FeatureSlice impl(s), 0 chord violations).",
            visitor.command_slices, visitor.feature_slices
        );
        return Ok(());
    }
    Err(format!(
        "slice-audit failed with {} violation(s):\n- {}",
        visitor.violations.len(),
        visitor.violations.join("\n- ")
    ))
}

#[derive(Default)]
struct SliceAuditVisitor {
    current_file: String,
    in_cfg_test: bool,
    in_slice_impl: bool,
    command_slices: usize,
    feature_slices: usize,
    violations: Vec<String>,
}

impl SliceAuditVisitor {
    fn scan_file(&mut self, path: &Path) -> BuildResult<()> {
        let text = read_text(path)?;
        let syntax =
            syn::parse_file(&text).map_err(|err| format!("parse {}: {err}", path.display()))?;
        self.current_file = path.display().to_string();
        self.in_cfg_test = false;
        self.in_slice_impl = false;
        self.visit_file(&syntax);
        Ok(())
    }

    fn check_slice_impl(&mut self, item: &ItemImpl) -> bool {
        let name = item
            .trait_
            .as_ref()
            .and_then(|(p, _)| p.segments.last())
            .map(|s| s.ident.to_string());
        match name.as_deref() {
            Some("CommandSlice") => {
                self.command_slices += 1;
                self.verify_methods(item, "CommandSlice", COMMAND_SLICE_METHODS);
                true
            }
            Some("FeatureSlice") => {
                self.feature_slices += 1;
                self.verify_methods(item, "FeatureSlice", FEATURE_SLICE_METHODS);
                true
            }
            _ => false,
        }
    }

    fn verify_methods(&mut self, item: &ItemImpl, trait_name: &str, required: &[&str]) {
        let present: Vec<String> = item
            .items
            .iter()
            .filter_map(|member| match member {
                ImplItem::Fn(func) => Some(func.sig.ident.to_string()),
                _ => None,
            })
            .collect();
        for method in required {
            if !present.iter().any(|name| name == method) {
                self.violations.push(format!(
                    "{}: impl {trait_name} missing required method `{method}`",
                    self.current_file
                ));
            }
        }
    }

    fn check_chord_call(&mut self, call: &ExprCall) {
        let Some(callee) = path_tail_pair(&call.func) else {
            return;
        };
        if callee == ("ShortcutChord", "parse")
            && let Some(raw) = call.args.first().and_then(extract_str_lit)
        {
            self.validate_chord_literal(&raw);
        }
        if callee == ("ShortcutChord", "try_new") && call.args.len() == 4 {
            self.check_try_new_literal(call);
        }
    }

    fn check_try_new_literal(&mut self, call: &ExprCall) {
        let mods_all_false = call.args.iter().skip(1).all(is_false_lit);
        if !mods_all_false {
            return;
        }
        if let Some(key) = call.args.first().and_then(extract_key_ident)
            && is_printable_physical_key(&key)
        {
            self.violations.push(format!(
                "{}: bare printable ShortcutChord::try_new({key}, false, false, false) violates ADR-0048",
                self.current_file
            ));
        }
    }

    fn validate_chord_literal(&mut self, raw: &str) {
        if is_bare_printable_chord(raw) {
            self.violations.push(format!(
                "{}: bare printable shortcut {raw:?} requires Shift, Ctrl, or Alt (ADR-0048)",
                self.current_file
            ));
        }
    }
}

impl<'ast> Visit<'ast> for SliceAuditVisitor {
    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        let was_test = self.in_cfg_test;
        if has_cfg_test(&node.attrs) {
            self.in_cfg_test = true;
        }
        visit::visit_item_mod(self, node);
        self.in_cfg_test = was_test;
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        if self.in_cfg_test || has_cfg_test(&node.attrs) {
            return;
        }
        let was_slice = self.in_slice_impl;
        if self.check_slice_impl(node) {
            self.in_slice_impl = true;
        }
        visit::visit_item_impl(self, node);
        self.in_slice_impl = was_slice;
    }

    fn visit_expr_match(&mut self, node: &'ast ExprMatch) {
        if self.in_slice_impl && !self.in_cfg_test && has_unguarded_wildcard(node) {
            self.violations.push(format!(
                "{}: wildcard `_ =>` arm inside CommandSlice/FeatureSlice match weakens enum exhaustiveness",
                self.current_file
            ));
        }
        visit::visit_expr_match(self, node);
    }

    fn visit_expr_call(&mut self, node: &'ast ExprCall) {
        if !self.in_cfg_test {
            self.check_chord_call(node);
        }
        visit::visit_expr_call(self, node);
    }

    fn visit_field_value(&mut self, node: &'ast FieldValue) {
        if !self.in_cfg_test
            && is_default_chord_field(&node.member)
            && let Some(raw) = extract_some_str_lit(&node.expr)
        {
            self.validate_chord_literal(&raw);
        }
        visit::visit_field_value(self, node);
    }
}

/// Return `true` when `raw` names a printable single-character key with no Ctrl/Alt/Shift modifier.
pub(crate) fn is_bare_printable_chord(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('+') {
        return false;
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() == 1 {
        let ch = chars[0];
        return ch.is_ascii_alphanumeric() || ch.is_ascii_punctuation() || ch == ' ';
    }
    trimmed.eq_ignore_ascii_case("space")
}

fn has_cfg_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && attr
                .meta
                .require_list()
                .is_ok_and(|list| list.tokens.to_string().contains("test"))
    })
}

fn has_unguarded_wildcard(node: &ExprMatch) -> bool {
    // An arm `_ if …` has the pattern `Pat::Guard` in syn 3, thus it is not a wildcard here.
    node.arms.iter().any(|arm| matches!(arm.pat, Pat::Wild(_)))
}

fn path_tail_pair(expr: &Expr) -> Option<(&str, &str)> {
    let Expr::Path(path) = expr else {
        return None;
    };
    let mut segs = path.path.segments.iter().rev();
    let method = segs.next()?.ident.to_string();
    let ty = segs.next()?.ident.to_string();
    match (ty.as_str(), method.as_str()) {
        ("ShortcutChord", "parse") => Some(("ShortcutChord", "parse")),
        ("ShortcutChord", "try_new") => Some(("ShortcutChord", "try_new")),
        _ => None,
    }
}

fn extract_str_lit(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(lit), ..
        }) => Some(lit.value()),
        _ => None,
    }
}

fn extract_some_str_lit(expr: &Expr) -> Option<String> {
    let Expr::Call(call) = expr else {
        return None;
    };
    let Expr::Path(path) = &*call.func else {
        return None;
    };
    let is_some = path
        .path
        .segments
        .last()
        .is_some_and(|seg| seg.ident == "Some");
    is_some.then(|| call.args.first().and_then(extract_str_lit))?
}

fn is_default_chord_field(member: &syn::Member) -> bool {
    matches!(member, syn::Member::Named(ident) if ident == "default_chord")
}

fn is_false_lit(expr: &Expr) -> bool {
    matches!(expr, Expr::Lit(ExprLit { lit: Lit::Bool(b), .. }) if !b.value)
}

fn extract_key_ident(expr: &Expr) -> Option<String> {
    let Expr::Path(path) = expr else {
        return None;
    };
    path.path.segments.last().map(|s| s.ident.to_string())
}

const PRINTABLE_SYMBOL_KEYS: &[&str] = &[
    "Space",
    "Apostrophe",
    "Comma",
    "Minus",
    "Period",
    "Slash",
    "Semicolon",
    "Equal",
    "LeftBracket",
    "Backslash",
    "RightBracket",
    "GraveAccent",
    "KeypadDecimal",
    "KeypadDivide",
    "KeypadMultiply",
    "KeypadSubtract",
    "KeypadAdd",
    "KeypadEqual",
];

fn is_printable_physical_key(ident: &str) -> bool {
    is_ascii_upper_key(ident)
        || is_numbered_key(ident, "Alpha")
        || is_numbered_key(ident, "Keypad")
        || PRINTABLE_SYMBOL_KEYS.contains(&ident)
}

fn is_ascii_upper_key(ident: &str) -> bool {
    ident.len() == 1 && ident.bytes().all(|b| b.is_ascii_uppercase())
}

fn is_numbered_key(ident: &str, prefix: &str) -> bool {
    ident
        .strip_prefix(prefix)
        .is_some_and(|rest| rest.len() == 1 && rest.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests;
