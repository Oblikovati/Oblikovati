// SPDX-License-Identifier: GPL-2.0-only
//! The rule is 4 to 20 lines for a function, and a docstring on each public function. Older code
//! does not follow it, thus each crate has a stored number that can only go down (PR #4444).

use crate::{
    archguard::{ast::CrateAstSummary, ast_helpers::has_cfg_test},
    bdd_crates::is_bdd_package,
    process::{BuildResult, Runner},
    tree::{read_text, relative_name, write_text},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    path::{Path, PathBuf},
};
use syn::{Attribute, Block, Signature, Visibility, spanned::Spanned};

/// The longest permitted function, from its `fn` to its last brace.
pub(crate) const MAX_FUNCTION_LINES: usize = 20;
/// The stored numbers. `cargo xtask archguard --lower-limits` writes them again.
pub(crate) const LIMITS_FILE: &str = "architecture/function-limits.toml";
const LIMITS_HEADER: &str = "# SPDX-License-Identifier: GPL-2.0-only
#
# For each crate: the functions with more than 20 lines, and the public functions without a
# docstring, in production code. `cargo xtask archguard` refuses a different number. When you
# correct a function, run `cargo xtask archguard --lower-limits`. Never increase a number.
";
/// More names than this do not help the reader.
const NAMES_IN_MESSAGE: usize = 15;
/// One function that does not follow the rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FoundFunction {
    pub(crate) file: PathBuf,
    pub(crate) line: usize,
    pub(crate) name: String,
    pub(crate) lines: usize,
}

/// The functions of one crate that do not follow the rule.
#[derive(Debug, Default)]
pub(crate) struct FunctionCensus {
    pub(crate) long: Vec<FoundFunction>,
    pub(crate) undocumented: Vec<FoundFunction>,
}

impl FunctionCensus {
    /// Count one function of production code. Only an inherent or a free function has `pub`.
    pub(super) fn record(
        &mut self,
        file: &Path,
        (attrs, vis): (&[Attribute], &Visibility),
        (sig, block): (&Signature, &Block),
    ) {
        let first = sig.fn_token.span().start().line;
        let found = FoundFunction {
            file: file.to_path_buf(),
            line: first,
            name: sig.ident.to_string(),
            lines: block.brace_token.span.close().end().line + 1 - first,
        };
        if is_undocumented(attrs, vis) {
            self.undocumented.push(found.clone());
        }
        if found.lines > MAX_FUNCTION_LINES {
            self.long.push(found);
        }
    }

    fn counts(&self) -> FunctionLimits {
        FunctionLimits {
            long: self.long.len(),
            undocumented: self.undocumented.len(),
        }
    }
}

/// A test needs no split and no docstring.
pub(super) fn is_test_function(attrs: &[Attribute]) -> bool {
    has_cfg_test(attrs) || attrs.iter().any(|attr| attr.path().is_ident("test"))
}

fn is_undocumented(attrs: &[Attribute], vis: &Visibility) -> bool {
    let documented = attrs.iter().any(|attr| attr.path().is_ident("doc"));
    matches!(vis, Visibility::Public(_)) && !documented
}

/// The stored numbers of one crate. A crate without a row must have none of these functions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FunctionLimits {
    pub(crate) long: usize,
    pub(crate) undocumented: usize,
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct LimitsFile {
    #[serde(default)]
    crates: BTreeMap<String, FunctionLimits>,
}

/// Compare the functions of each crate with its stored numbers.
pub(crate) fn check_function_limits(
    root: &Path,
    summaries: &BTreeMap<String, CrateAstSummary>,
    runner: &dyn Runner,
    violations: &mut Vec<String>,
) -> BuildResult<()> {
    // Without the file each crate has the limit zero, and the other violations stay visible.
    let stored = read_limits(root).unwrap_or_else(|cause| {
        violations.push(cause);
        LimitsFile::default()
    });
    let stored = stored.crates;
    for (name, summary) in production_crates(summaries) {
        let limits = stored.get(name).copied().unwrap_or_default();
        for rule in Rule::of(&summary.functions, limits) {
            violations.extend(rule.violation(root, name, runner)?);
        }
    }
    Ok(())
}

/// Store the numbers of now. A number that would go up is refused and nothing is written.
pub(crate) fn lower_limits(
    root: &Path,
    summaries: &BTreeMap<String, CrateAstSummary>,
) -> BuildResult<()> {
    let stored = read_limits(root)?.crates;
    let mut lowered = LimitsFile::default();
    for (name, summary) in production_crates(summaries) {
        let (old, new) = (stored.get(name).copied(), summary.functions.counts());
        let old = old.unwrap_or_default();
        if new.long > old.long || new.undocumented > old.undocumented {
            return Err(format!(
                "{LIMITS_FILE}: {name} has {new:?}, expected at most {old:?}; run `cargo xtask archguard` for the names"
            ));
        }
        lowered.crates.insert(name.clone(), new);
    }
    let rows = toml::to_string(&lowered).map_err(|cause| format!("{LIMITS_FILE}: {cause}"))?;
    write_text(&root.join(LIMITS_FILE), &format!("{LIMITS_HEADER}\n{rows}"))
}

fn read_limits(root: &Path) -> BuildResult<LimitsFile> {
    toml::from_str(&read_text(&root.join(LIMITS_FILE))?)
        .map_err(|cause| format!("{LIMITS_FILE}: {cause}"))
}

/// The crates of the live scenarios have only tests, and `step_checks` counts their functions.
fn production_crates(
    summaries: &BTreeMap<String, CrateAstSummary>,
) -> impl Iterator<Item = (&String, &CrateAstSummary)> {
    summaries.iter().filter(|(name, _)| !is_bdd_package(name))
}

/// One of the two rules, with what a crate has and what it can have.
struct Rule<'a> {
    what: &'static str,
    repair: &'static str,
    found: &'a [FoundFunction],
    limit: usize,
}

impl<'a> Rule<'a> {
    fn of(census: &'a FunctionCensus, limits: FunctionLimits) -> [Self; 2] {
        [
            Rule {
                what: "functions with more than 20 lines",
                repair: "split the new one",
                found: &census.long,
                limit: limits.long,
            },
            Rule {
                what: "public functions without a docstring",
                repair: "write the intent and one example",
                found: &census.undocumented,
                limit: limits.undocumented,
            },
        ]
    }

    fn violation(
        &self,
        root: &Path,
        name: &str,
        runner: &dyn Runner,
    ) -> BuildResult<Option<String>> {
        let (count, limit, what) = (self.found.len(), self.limit, self.what);
        if count == limit {
            return Ok(None);
        }
        let head = format!("Ratchet: {name} has {count} {what}, expected {limit}");
        if count < limit {
            let lower = "run `cargo xtask archguard --lower-limits` to keep the improvement";
            return Ok(Some(format!("{head}; {lower}")));
        }
        let names = self.suspects(root, &changed_files(root, runner))?;
        Ok(Some(format!("{head}; {}:{names}", self.repair)))
    }

    /// The functions in the files that this branch changed, or all when git knows no change.
    fn suspects(&self, root: &Path, changed: &BTreeSet<String>) -> BuildResult<String> {
        let mut rows = Vec::new();
        for one in self.found {
            rows.push((relative_name(root, &one.file)?, one));
        }
        let touched = |(file, _): &(String, &FoundFunction)| changed.contains(file);
        if rows.iter().any(touched) {
            rows.retain(touched);
        }
        let more = rows.len().saturating_sub(NAMES_IN_MESSAGE);
        let shown = rows.iter().take(NAMES_IN_MESSAGE);
        let mut text: String = shown
            .map(|(file, one)| format!("\n    {file}:{one}"))
            .collect();
        if more > 0 {
            text.push_str(&format!("\n    and {more} more"));
        }
        Ok(text)
    }
}

impl fmt::Display for FoundFunction {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{} {} ({} lines)", self.line, self.name, self.lines)
    }
}

/// The files that differ from `origin/rust`. The names only shorten a message, thus a copy
/// without that branch gives none.
fn changed_files(root: &Path, runner: &dyn Runner) -> BTreeSet<String> {
    let arguments = ["diff", "--name-only", "--merge-base", "origin/rust"];
    let listed = runner.output(root, "git", &arguments).unwrap_or_default();
    listed.lines().map(str::to_owned).collect()
}
