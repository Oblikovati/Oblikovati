// SPDX-License-Identifier: GPL-2.0-only
//! Scenario declarations, not acceptance results or expanded example counts.
use super::{ScenarioSource, describe};
use crate::digest_text::{lower_hex, sha256_hex};
use crate::process::{BuildResult, Runner};
use gherkin::{Background, Feature, Scenario, Step, StepType};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, path::Path};

#[derive(Debug, Serialize, PartialEq, Eq)]
pub(super) struct ScenarioLedger {
    source_revision: String,
    scenarios: Vec<ScenarioRow>,
}
#[derive(Debug, Default, Serialize, PartialEq, Eq)]
struct ScenarioRow {
    id: String,
    path: String,
    area: String,
    feature: String,
    source_sha256: String,
    line: usize,
    scenario: String,
    rule: Option<String>,
    background_steps: Vec<StepSignature>,
    scenario_steps: Vec<StepSignature>,
    arguments_recorded: bool,
    outline: bool,
    #[serde(skip_serializing_if = "is_false")]
    capture_only: bool,
    #[serde(skip_serializing_if = "is_false")]
    capture_host_only: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    examples: Vec<ExampleRow>,
    #[serde(skip_serializing_if = "is_false")]
    outline_step_arguments: bool,
    milestone: Option<String>,
    owner: Option<String>,
    state: &'static str,
    source_error: Option<String>,
    last_receipt: Option<String>,
}
pub(super) fn verify_checkout(root: &Path, revision: &str, runner: &dyn Runner) -> BuildResult<()> {
    if !root.join(".git").exists() {
        return Err(format!(
            "scenario root {root:?}: expected its own Git checkout"
        ));
    }
    let actual = runner.output(root, "git", &["rev-parse", "HEAD"])?;
    if actual.trim() != revision {
        return Err(format!(
            "scenario revision {:?}: expected checkout commit {revision}",
            actual.trim()
        ));
    }
    verify_clean(root, runner)
}
fn verify_clean(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let status = ["status", "--porcelain", "--untracked-files=all"];
    let ls = [
        "ls-files",
        "--others",
        "--ignored",
        "--exclude-standard",
        "--",
        "features",
    ];
    let dirty = runner.output(root, "git", &status)?;
    let ignored = runner.output(root, "git", &ls)?;
    if !dirty.trim().is_empty() || !ignored.trim().is_empty() {
        return Err(format!(
            "scenario root {root:?}: expected clean source, got {dirty:?} and ignored files {ignored:?}"
        ));
    }
    Ok(())
}

pub(super) fn inventory(
    root: &Path,
    revision: &str,
    source: &mut impl ScenarioSource,
) -> BuildResult<ScenarioLedger> {
    if revision.len() != 40 || !revision.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!(
            "scenario revision {revision:?}: expected a 40-character Git commit"
        ));
    }
    build_inventory(root, revision, source)
}
pub(super) fn local_inventory(
    root: &Path,
    source: &mut impl ScenarioSource,
) -> BuildResult<ScenarioLedger> {
    build_inventory(root, "unversioned", source)
}
fn build_inventory(
    root: &Path,
    revision: &str,
    source: &mut impl ScenarioSource,
) -> BuildResult<ScenarioLedger> {
    let mut paths = source.feature_paths(root)?;
    paths.sort();
    let rows = collect_rows(root, paths, source)?;
    if rows.is_empty() {
        return Err(format!(
            "scenario root {root:?}: expected scenario declarations"
        ));
    }
    Ok(ScenarioLedger {
        source_revision: revision.to_owned(),
        scenarios: rows,
    })
}
fn collect_rows(
    root: &Path,
    paths: Vec<std::path::PathBuf>,
    source: &mut impl ScenarioSource,
) -> BuildResult<Vec<ScenarioRow>> {
    let mut rows = Vec::new();
    let mut errors = Vec::new();
    for path in paths {
        match read_feature_rows(root, &path, source) {
            Ok(feature_rows) => rows.extend(feature_rows),
            Err(error) => errors.push(error),
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok(rows)
}

fn read_feature_rows(
    root: &Path,
    path: &Path,
    source: &mut impl ScenarioSource,
) -> BuildResult<Vec<ScenarioRow>> {
    let feature_source = describe(root, path, source)?;
    let bytes = source.read(path)?;
    if sha256_hex(&bytes) != feature_source.sha256 {
        return Err(format!(
            "scenario source {path:?}: expected unchanged bytes during inventory"
        ));
    }
    let relative = Path::new(&feature_source.path);
    let (declarations, error) = match parse_feature(relative, &bytes) {
        Ok(feature) => (parsed_declarations(&feature), None),
        Err(error) => (fallback_declarations(relative, &bytes)?, Some(error)),
    };
    unique_rows(path, &feature_source, declarations, error.as_deref())
}
fn unique_rows(
    path: &Path,
    feature: &super::ScenarioFeatureSource,
    declarations: Vec<Declaration>,
    error: Option<&str>,
) -> BuildResult<Vec<ScenarioRow>> {
    let mut ids = BTreeSet::new();
    let mut rows = Vec::with_capacity(declarations.len());
    for decl in declarations {
        let row = describe_scenario(feature, &decl, error);
        if !ids.insert(row.id.clone()) {
            let name = &decl.name;
            return Err(format!(
                "scenario {name:?} in {path:?}: expected unique names within a feature"
            ));
        }
        rows.push(row);
    }
    Ok(rows)
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StepSignature {
    line: usize,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    table: Option<Vec<Vec<String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    docstring: Option<String>,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct ExampleRow {
    line: usize,
    columns: Vec<String>,
    values: Vec<String>,
}
impl ExampleRow {
    fn fill(&self, text: &str) -> String {
        let pairs = self.columns.iter().zip(&self.values);
        pairs.fold(text.to_owned(), |text, (column, value)| {
            text.replace(&format!("<{column}>"), value)
        })
    }
}
fn is_false(value: &bool) -> bool {
    !value
}
#[derive(Debug)]
pub(super) struct Declaration {
    name: String,
    line: usize,
    rule: Option<String>,
    background_steps: Vec<StepSignature>,
    scenario_steps: Vec<StepSignature>,
    outline: bool,
    capture_only: bool,
    capture_host_only: bool,
    examples: Vec<ExampleRow>,
    outline_step_arguments: bool,
}
fn parsed_declarations(feature: &Feature) -> Vec<Declaration> {
    let (fc, fh) = (capture_tag(&feature.tags), host_tag(&feature.tags));
    let mut out: Vec<_> = feature
        .scenarios
        .iter()
        .map(|s| parsed_declaration(s, None, (feature.background.as_ref(), None), (fc, fh)))
        .collect();
    for rule in &feature.rules {
        let tags = (fc || capture_tag(&rule.tags), fh || host_tag(&rule.tags));
        let bgs = (feature.background.as_ref(), rule.background.as_ref());
        out.extend(
            rule.scenarios
                .iter()
                .map(|s| parsed_declaration(s, Some(&rule.name), bgs, tags)),
        );
    }
    out
}
fn parsed_declaration(
    s: &Scenario,
    rule: Option<&String>,
    (feat_bg, rule_bg): (Option<&Background>, Option<&Background>),
    (cap, host): (bool, bool),
) -> Declaration {
    let bgs = background_steps(feat_bg).chain(background_steps(rule_bg));
    Declaration {
        name: s.name.clone(),
        line: s.position.line,
        rule: rule.cloned(),
        background_steps: bgs.map(step_signature).collect(),
        scenario_steps: s.steps.iter().map(step_signature).collect(),
        outline: is_outline_scenario(s),
        capture_only: cap || capture_tag(&s.tags),
        capture_host_only: host || host_tag(&s.tags),
        examples: example_rows(s),
        outline_step_arguments: !s.examples.is_empty() && has_step_arguments(s, feat_bg, rule_bg),
    }
}

fn is_outline_scenario(s: &Scenario) -> bool {
    !s.examples.is_empty() || matches!(s.keyword.as_str(), "Scenario Outline" | "Scenario Template")
}

fn has_step_arguments(s: &Scenario, fbg: Option<&Background>, rbg: Option<&Background>) -> bool {
    s.steps
        .iter()
        .chain(background_steps(fbg))
        .chain(background_steps(rbg))
        .any(|step| step.docstring.is_some() || step.table.is_some())
}
fn capture_tag(tags: &[String]) -> bool {
    tags.iter()
        .any(|tag| tag.trim_start_matches('@') == "capture_only")
}
fn host_tag(tags: &[String]) -> bool {
    tags.iter()
        .any(|tag| tag.trim_start_matches('@') == "capture_host_only")
}
fn example_rows(scenario: &Scenario) -> Vec<ExampleRow> {
    scenario
        .examples
        .iter()
        .flat_map(rows_for_example)
        .collect()
}

fn rows_for_example(example: &gherkin::Examples) -> Vec<ExampleRow> {
    let rows = example
        .table
        .as_ref()
        .map(|t| t.rows.as_slice())
        .unwrap_or_default();
    let columns = rows.first().cloned().unwrap_or_default();
    rows.iter()
        .skip(1)
        .enumerate()
        .map(|(index, values)| ExampleRow {
            line: example.position.line + index + 2,
            columns: columns.clone(),
            values: values.clone(),
        })
        .collect()
}
fn background_steps(background: Option<&Background>) -> impl Iterator<Item = &Step> {
    background.into_iter().flat_map(|item| item.steps.iter())
}
fn step_signature(step: &Step) -> StepSignature {
    StepSignature {
        line: step.position.line,
        name: step.value.clone(),
        table: step.table.as_ref().map(|table| table.rows.clone()),
        docstring: step.docstring.clone(),
    }
}

/// Each scenario with the backgrounds that run before it.
pub(super) fn scenario_step_lists(feature: &Feature) -> Vec<(&Scenario, Vec<&Background>)> {
    let own = feature.background.iter();
    let direct = feature
        .scenarios
        .iter()
        .map(|scenario| (scenario, own.clone().collect()));
    let ruled = feature.rules.iter().flat_map(|rule| {
        let backgrounds: Vec<_> = own.clone().chain(&rule.background).collect();
        let scenarios = rule.scenarios.iter();
        scenarios.map(move |scenario| (scenario, backgrounds.clone()))
    });
    direct.chain(ruled).collect()
}

/// The texts of the `wanted` steps that run, with the values of each example.
pub(super) fn expanded_steps(
    scenario: &Scenario,
    backgrounds: &[&Background],
    wanted: StepType,
) -> Vec<String> {
    let before = backgrounds.iter().flat_map(|one| &one.steps);
    let texts: Vec<&str> = before
        .chain(&scenario.steps)
        .filter(|step| step.ty == wanted)
        .map(|step| step.value.as_str())
        .collect();
    let examples = example_rows(scenario);
    if examples.is_empty() {
        return texts.into_iter().map(str::to_owned).collect();
    }
    let filled = |row: &ExampleRow| texts.iter().map(|text| row.fill(text)).collect::<Vec<_>>();
    examples.iter().flat_map(filled).collect()
}

pub(super) fn fallback_declarations(path: &Path, bytes: &[u8]) -> BuildResult<Vec<Declaration>> {
    let text = std::str::from_utf8(bytes)
        .map_err(|e| format!("scenario source {path:?}: expected UTF-8: {e}"))?;
    let mut delimiter: Option<&str> = None;
    let mut declarations = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim_start();
        if !toggle_docstring(line, &mut delimiter)
            && let Some(decl) = fallback_declaration(line, index + 1)
        {
            declarations.push(decl);
        }
    }
    if declarations.is_empty() {
        let msg = "expected scenario declarations in invalid Gherkin";
        return Err(format!("scenario source {path:?}: {msg}"));
    }
    Ok(declarations)
}

fn toggle_docstring(line: &str, delimiter: &mut Option<&'static str>) -> bool {
    if let Some(current) = *delimiter {
        if line.starts_with(current) {
            *delimiter = None;
        }
        return true;
    }
    for fence in ["\"\"\"", "```"] {
        if line.starts_with(fence) {
            *delimiter = Some(fence);
            return true;
        }
    }
    false
}
const FALLBACK_PREFIXES: &[(&str, bool)] = &[
    ("Scenario:", false),
    ("Scenario Outline:", true),
    ("Scenario Template:", true),
];

fn fallback_declaration(line: &str, line_no: usize) -> Option<Declaration> {
    let (name, outline) = FALLBACK_PREFIXES
        .iter()
        .find_map(|&(p, o)| line.strip_prefix(p).map(|n| (n.trim().to_owned(), o)))?;
    Some(Declaration {
        name,
        line: line_no,
        rule: None,
        background_steps: Vec::new(),
        scenario_steps: Vec::new(),
        outline,
        capture_only: false,
        capture_host_only: false,
        examples: Vec::new(),
        outline_step_arguments: false,
    })
}

pub(super) fn parse_feature(path: &Path, bytes: &[u8]) -> BuildResult<Feature> {
    let text = std::str::from_utf8(bytes)
        .map_err(|error| format!("scenario source {path:?}: expected UTF-8: {error}"))?;
    let mut content = text.to_owned();
    if !content.ends_with('\n') {
        content.push('\n');
    }
    Feature::parse(&content, Default::default())
        .map_err(|error| format!("scenario source {path:?}: expected valid Gherkin: {error}"))
}
fn scenario_id(path: &str, name: &str) -> String {
    let mut identity = Sha256::new();
    identity.update(path.as_bytes());
    identity.update([0]);
    identity.update(name.as_bytes());
    format!("scenario:{}", lower_hex(&identity.finalize()))
}

fn describe_scenario(
    feature: &super::ScenarioFeatureSource,
    scenario: &Declaration,
    error: Option<&str>,
) -> ScenarioRow {
    ScenarioRow {
        id: scenario_id(&feature.path, &scenario.name),
        path: feature.path.clone(),
        area: feature.area.clone(),
        feature: feature.feature.clone(),
        source_sha256: feature.sha256.clone(),
        arguments_recorded: error.is_none(),
        state: scenario_state(error),
        source_error: error.map(str::to_owned),
        ..Default::default()
    }
    .with_declaration(scenario)
}

fn scenario_state(error: Option<&str>) -> &'static str {
    if error.is_some() {
        "blocked"
    } else {
        "inventoried"
    }
}

impl ScenarioRow {
    fn with_declaration(mut self, scenario: &Declaration) -> Self {
        self.line = scenario.line;
        self.scenario = scenario.name.clone();
        self.rule = scenario.rule.clone();
        self.background_steps = scenario.background_steps.clone();
        self.scenario_steps = scenario.scenario_steps.clone();
        self.outline = scenario.outline;
        self.capture_only = scenario.capture_only;
        self.capture_host_only = scenario.capture_host_only;
        self.examples = scenario.examples.clone();
        self.outline_step_arguments = scenario.outline_step_arguments;
        self
    }
}
#[cfg(test)]
#[path = "ledger_tests.rs"]
mod tests;
