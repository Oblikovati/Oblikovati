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
#[derive(Debug, Serialize, PartialEq, Eq)]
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
    let dirty = runner.output(
        root,
        "git",
        &["status", "--porcelain", "--untracked-files=all"],
    )?;
    let ignored = runner.output(
        root,
        "git",
        &[
            "ls-files",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--",
            "features",
        ],
    )?;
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
    declarations
        .into_iter()
        .map(|declaration| {
            let row = describe_scenario(feature, &declaration, error);
            if !ids.insert(row.id.clone()) {
                return Err(format!(
                    "scenario {:?} in {path:?}: expected unique names within a feature",
                    declaration.name
                ));
            }
            Ok(row)
        })
        .collect()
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
    let mut declarations = Vec::new();
    for scenario in &feature.scenarios {
        declarations.push(parsed_declaration(
            scenario,
            None,
            feature.background.as_ref(),
            None,
            capture_tag(&feature.tags),
            host_tag(&feature.tags),
        ));
    }
    for rule in &feature.rules {
        for scenario in &rule.scenarios {
            declarations.push(parsed_declaration(
                scenario,
                Some(&rule.name),
                feature.background.as_ref(),
                rule.background.as_ref(),
                capture_tag(&feature.tags) || capture_tag(&rule.tags),
                host_tag(&feature.tags) || host_tag(&rule.tags),
            ));
        }
    }
    declarations
}
fn parsed_declaration(
    scenario: &Scenario,
    rule: Option<&String>,
    feature_background: Option<&Background>,
    rule_background: Option<&Background>,
    inherited_capture: bool,
    inherited_host: bool,
) -> Declaration {
    let backgrounds = background_steps(feature_background).chain(background_steps(rule_background));
    Declaration {
        name: scenario.name.clone(),
        line: scenario.position.line,
        rule: rule.cloned(),
        background_steps: backgrounds.map(step_signature).collect(),
        scenario_steps: scenario.steps.iter().map(step_signature).collect(),
        outline: !scenario.examples.is_empty()
            || matches!(
                scenario.keyword.as_str(),
                "Scenario Outline" | "Scenario Template"
            ),
        capture_only: inherited_capture || capture_tag(&scenario.tags),
        capture_host_only: inherited_host || host_tag(&scenario.tags),
        examples: example_rows(scenario),
        outline_step_arguments: !scenario.examples.is_empty()
            && scenario
                .steps
                .iter()
                .chain(background_steps(feature_background))
                .chain(background_steps(rule_background))
                .any(|step| step.docstring.is_some() || step.table.is_some()),
    }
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
        .flat_map(|example| {
            let rows = example
                .table
                .as_ref()
                .map(|table| table.rows.as_slice())
                .unwrap_or_default();
            let columns = rows.first().cloned().unwrap_or_default();
            rows.iter()
                .skip(1)
                .enumerate()
                .map(move |(index, values)| ExampleRow {
                    line: example.position.line + index + 2,
                    columns: columns.clone(),
                    values: values.clone(),
                })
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
        .map_err(|error| format!("scenario source {path:?}: expected UTF-8: {error}"))?;
    let mut delimiter: Option<&str> = None;
    let mut declarations = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim_start();
        if let Some(current) = delimiter {
            if line.starts_with(current) {
                delimiter = None;
            }
            continue;
        }
        if line.starts_with("\"\"\"") {
            delimiter = Some("\"\"\"");
            continue;
        }
        if line.starts_with("```") {
            delimiter = Some("```");
            continue;
        }
        if let Some(declaration) = fallback_declaration(line, index + 1) {
            declarations.push(declaration);
        }
    }
    if declarations.is_empty() {
        return Err(format!(
            "scenario source {path:?}: expected scenario declarations in invalid Gherkin"
        ));
    }
    Ok(declarations)
}
fn fallback_declaration(line: &str, position: usize) -> Option<Declaration> {
    for (prefix, outline) in [
        ("Scenario:", false),
        ("Scenario Outline:", true),
        ("Scenario Template:", true),
    ] {
        if let Some(name) = line.strip_prefix(prefix) {
            return Some(Declaration {
                name: name.trim().to_owned(),
                line: position,
                rule: None,
                background_steps: Vec::new(),
                scenario_steps: Vec::new(),
                outline,
                capture_only: false,
                capture_host_only: false,
                examples: Vec::new(),
                outline_step_arguments: false,
            });
        }
    }
    None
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
fn describe_scenario(
    feature: &super::ScenarioFeatureSource,
    scenario: &Declaration,
    error: Option<&str>,
) -> ScenarioRow {
    let mut identity = Sha256::new();
    identity.update(feature.path.as_bytes());
    identity.update([0]);
    identity.update(scenario.name.as_bytes());
    ScenarioRow {
        id: format!("scenario:{}", lower_hex(&identity.finalize())),
        path: feature.path.clone(),
        area: feature.area.clone(),
        feature: feature.feature.clone(),
        source_sha256: feature.sha256.clone(),
        line: scenario.line,
        scenario: scenario.name.clone(),
        rule: scenario.rule.clone(),
        background_steps: scenario.background_steps.clone(),
        scenario_steps: scenario.scenario_steps.clone(),
        arguments_recorded: error.is_none(),
        outline: scenario.outline,
        capture_only: scenario.capture_only,
        capture_host_only: scenario.capture_host_only,
        examples: scenario.examples.clone(),
        outline_step_arguments: scenario.outline_step_arguments,
        milestone: None,
        owner: None,
        state: if error.is_some() {
            "blocked"
        } else {
            "inventoried"
        },
        source_error: error.map(str::to_owned),
        last_receipt: None,
    }
}
#[cfg(test)]
#[path = "ledger_tests.rs"]
mod tests;
