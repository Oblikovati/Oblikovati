// SPDX-License-Identifier: GPL-2.0-only
//! The texts of the `#[then]` bindings without a check, to find the scenarios that use them (#4405).

use super::{
    bdd_reachability::visit_compiled_crate,
    step_checks::{has_no_check, is_step_attr},
};
use crate::process::BuildResult;
use regex::Regex;
use std::{collections::BTreeSet, path::PathBuf};
use syn::{
    Attribute, Expr, ExprLit, ItemFn, Lit, LitStr, MetaNameValue,
    visit::{self, Visit},
};

/// The step texts that a binding accepts, but that nothing examines.
#[derive(Debug, Default)]
pub(crate) struct UncheckedSteps {
    texts: BTreeSet<String>,
    patterns: Vec<Regex>,
}

impl UncheckedSteps {
    /// Read the bindings of the BDD crates at `crate_dirs`.
    ///
    /// # Example
    /// ```ignore
    /// let steps = UncheckedSteps::read(&bdd_crate_dirs(root))?;
    /// ```
    pub(crate) fn read(crate_dirs: &[PathBuf]) -> BuildResult<Self> {
        let mut found = UncheckedAttributes::default();
        for folder in crate_dirs {
            visit_compiled_crate(folder, &mut |file| found.visit_file(file))?;
        }
        let mut steps = Self::default();
        for attribute in &found.0 {
            steps.add(attribute)?;
        }
        Ok(steps)
    }

    /// The number of bindings without a check.
    pub(crate) fn len(&self) -> usize {
        self.texts.len() + self.patterns.len()
    }

    /// The text or the pattern of the binding for `step`, if that binding has no check.
    pub(crate) fn binding_of(&self, step: &str) -> Option<&str> {
        let text = self.texts.get(step).map(String::as_str);
        let pattern = || self.patterns.iter().find(|one| one.is_match(step));
        text.or_else(|| pattern().map(Regex::as_str))
    }

    fn add(&mut self, attribute: &Attribute) -> BuildResult<()> {
        if let Ok(text) = attribute.parse_args::<LitStr>() {
            self.texts.insert(text.value());
            return Ok(());
        }
        self.patterns.push(pattern_of(attribute)?);
        Ok(())
    }
}

#[derive(Default)]
struct UncheckedAttributes(Vec<Attribute>);

impl<'ast> Visit<'ast> for UncheckedAttributes {
    fn visit_item_fn(&mut self, item: &'ast ItemFn) {
        if has_no_check(item) {
            let checks = item.attrs.iter().filter(|a| is_step_attr(a, "then"));
            self.0.extend(checks.cloned());
        }
        visit::visit_item_fn(self, item);
    }
}

fn pattern_of(attribute: &Attribute) -> BuildResult<Regex> {
    let named = attribute
        .parse_args::<MetaNameValue>()
        .map_err(|error| format!("#[then] arguments: expected one text or pattern: {error}"))?;
    let Expr::Lit(ExprLit {
        lit: Lit::Str(value),
        ..
    }) = &named.value
    else {
        return Err("#[then] pattern: expected a string literal".into());
    };
    let value = value.value();
    let pattern = match named.path.get_ident().map(ToString::to_string).as_deref() {
        Some("regex") => value,
        Some("expr") => expression_pattern(&value)?,
        other => return Err(format!("#[then] key {other:?}: expected regex or expr")),
    };
    Regex::new(&pattern)
        .map_err(|error| format!("#[then] pattern {pattern:?}: expected a valid regex: {error}"))
}

/// The regular expression for a Cucumber expression with the parameters that the steps use.
fn expression_pattern(expression: &str) -> BuildResult<String> {
    if expression.contains(['(', '/', '\\']) {
        return Err(format!(
            "Cucumber expression {expression:?}: expected only text and parameters"
        ));
    }
    let mut pattern = String::from("^");
    let mut rest = expression;
    while let Some((text, tail)) = rest.split_once('{') {
        let (name, after) = tail.split_once('}').ok_or_else(|| {
            format!("Cucumber expression {expression:?}: expected a closed parameter")
        })?;
        pattern += &regex::escape(text);
        pattern += parameter_pattern(name)?;
        rest = after;
    }
    Ok(pattern + &regex::escape(rest) + "$")
}

fn parameter_pattern(name: &str) -> BuildResult<&'static str> {
    match name {
        "string" => Ok(r#"(?:"[^"]*"|'[^']*')"#),
        "word" => Ok(r"\S+"),
        "int" => Ok(r"-?\d+"),
        "float" => Ok(r"[+-]?\d*\.?\d+"),
        _ => Err(format!(
            "Cucumber parameter {name:?}: expected string, word, int, or float"
        )),
    }
}
