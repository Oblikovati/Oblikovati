// SPDX-License-Identifier: GPL-2.0-only
//! One line for each scenario of a run, and the total of each feature (#4429).

use super::ledger::write_stdout;
use crate::process::BuildResult;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::Path};

/// The complete reason of a failure is in `cucumber.json`.
const REASON_LIMIT: usize = 400;

/// A scenario that the jobs had to run.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct PlannedScenario {
    pub(super) feature: String,
    pub(super) line: u64,
    pub(super) name: String,
}

/// The name of a scenario and its first failure.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(super) struct ScenarioResult {
    pub(super) name: String,
    pub(super) failure: Option<String>,
}

/// The results by feature and source line.
pub(super) type Results = BTreeMap<(String, u64), ScenarioResult>;

/// The results in `cucumber.json`; a run without a scenario has no such file.
pub(super) fn run_results(reports: &Path) -> BuildResult<Results> {
    let path = reports.join("cucumber.json");
    if !path.is_file() {
        return Ok(Results::new());
    }
    Ok(read_results(&read_json(&path)?))
}

/// Print the results and write them to `summary.txt`.
pub(super) fn print_summary(reports: &Path, results: &Results) -> BuildResult<()> {
    let text = render(results);
    let target = reports.join("summary.txt");
    fs::write(&target, &text).map_err(|cause| format!("write {}: {cause}", target.display()))?;
    write_stdout(&format!("{text}Summary: {}\n", target.display()))
}

pub(super) fn failures(results: &Results) -> usize {
    let failed = results.values().filter(|result| result.failure.is_some());
    failed.count()
}

pub(super) fn read_json(path: &Path) -> BuildResult<Value> {
    let text =
        fs::read_to_string(path).map_err(|cause| format!("read {}: {cause}", path.display()))?;
    serde_json::from_str(&text).map_err(|cause| format!("parse {}: {cause}", path.display()))
}

/// The elements of a list field; a missing field has none.
pub(super) fn items<'a>(value: &'a Value, field: &str) -> &'a [Value] {
    value[field].as_array().map_or(&[], Vec::as_slice)
}

/// "tmp/oblikovati-bdd-JP0ghc/checkout/features/sketch/text/scenario.feature" gives
/// "features/sketch/text/scenario.feature": each job has its own copy of the source.
pub(super) fn source_name(uri: &str) -> &str {
    uri.find("features/").map_or(uri, |start| &uri[start..])
}

fn read_results(features: &Value) -> Results {
    let mut results = Results::new();
    for feature in features.as_array().into_iter().flatten() {
        let name = source_name(feature["uri"].as_str().unwrap_or_default());
        for element in items(feature, "elements") {
            add_element(&mut results, name, element);
        }
    }
    results
}

/// The background and the steps of one scenario are two elements with the same line.
fn add_element(results: &mut Results, feature: &str, element: &Value) {
    let line = element["line"].as_u64().unwrap_or_default();
    let name = element["name"].as_str().unwrap_or_default();
    let result = results
        .entry((feature.to_owned(), line))
        .or_insert_with(|| ScenarioResult {
            name: name.to_owned(),
            failure: None,
        });
    result.failure = result.failure.take().or_else(|| first_failure(element));
}

fn first_failure(element: &Value) -> Option<String> {
    let steps = ["before", "steps", "after"].into_iter();
    let mut steps = steps.flat_map(|field| items(element, field));
    let failed = steps.find(|step| step["result"]["status"] != "passed")?;
    let keyword = failed["keyword"].as_str().unwrap_or("Hook ");
    let text = failed["name"].as_str().unwrap_or_default();
    let line = failed["line"].as_u64().unwrap_or_default();
    Some(format!(
        "line {line} {keyword}{text}: {}",
        reason(&failed["result"])
    ))
}

/// The message without the place of the binding, on one line.
fn reason(result: &Value) -> String {
    let message = result["error_message"].as_str().unwrap_or_default();
    let lines = message
        .lines()
        .filter(|line| !line.starts_with("Matched: "));
    let text = lines.collect::<Vec<_>>().join(" ");
    let text = text.replace("Step panicked. Captured output: ", "");
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let status = result["status"].as_str().unwrap_or("no status");
    match words.char_indices().nth(REASON_LIMIT) {
        Some((end, _)) => format!("{status}: {}...", &words[..end]),
        None => format!("{status}: {words}"),
    }
}

/// A scenario of `plan` without a result is a failure: its job ended too early.
pub(super) fn add_lost_scenarios(results: &mut Results, plan: &[PlannedScenario]) {
    for planned in plan {
        let key = (planned.feature.clone(), planned.line);
        results.entry(key).or_insert_with(|| ScenarioResult {
            name: planned.name.clone(),
            failure: Some("no result: its job ended before the scenario".into()),
        });
    }
}

pub(super) fn render(results: &Results) -> String {
    let mut text = String::new();
    let mut totals: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for (key, result) in results {
        let total = totals.entry(&key.0).or_default();
        total.1 += 1;
        total.0 += usize::from(result.failure.is_none());
        text += &scenario_line(&label(key, result), result);
    }
    for (feature, (passed, all)) in totals {
        text += &format!("TOTAL {}: {passed} of {all} passed\n", short(feature));
    }
    text
}

/// "sketch/fillet:9 Undo" is the scenario in line 9.
pub(super) fn label((feature, line): &(String, u64), result: &ScenarioResult) -> String {
    format!("{}:{line} {}", short(feature), result.name)
}

pub(super) fn scenario_line(label: &str, result: &ScenarioResult) -> String {
    match &result.failure {
        None => format!("PASS {label}\n"),
        Some(failure) => format!("FAIL {label} | {failure}\n"),
    }
}

/// "features/sketch/text/scenario.feature" gives "sketch/text", and "features/solid-model/rib/rib.feature"
/// gives "solid-model/rib": these are the names that `--area` and `--feature` accept.
fn short(feature: &str) -> &str {
    let name = feature.strip_prefix("features/").unwrap_or(feature);
    let name = name.strip_suffix(".feature").unwrap_or(name);
    match name.rsplit_once('/') {
        Some((folder, file)) if file == "scenario" || folder.ends_with(&format!("/{file}")) => {
            folder
        }
        _ => name,
    }
}

#[cfg(test)]
#[path = "summary_tests.rs"]
mod tests;
