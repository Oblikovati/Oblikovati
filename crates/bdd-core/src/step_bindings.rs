// SPDX-License-Identifier: GPL-2.0-only
//! Real Cucumber step-binding resolution for `.feature` files against [`crate::BddWorld`].

use crate::step_index::StepIndex;
use cucumber::gherkin::{Feature, Rule, Scenario, Step, StepType};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

/// The number of uses of each step text.
type StepUse = HashMap<(StepType, String), usize>;

/// Aggregate step-binding counts produced by matching parsed Gherkin steps against `BddWorld`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepBindingSummary {
    pub scenario_count: usize,
    pub step_count: usize,
    pub bound_steps: usize,
    pub unbound_steps: usize,
    pub ambiguous_steps: usize,
    /// Each step without a binding, one time: "When I press OK".
    pub unbound: Vec<String>,
    /// Each step with more than one binding, one time.
    pub ambiguous: Vec<String>,
}

/// Evaluate real step bindings for all `files` against the bindings of `BddWorld`.
///
/// # Example
/// ```
/// use oblikovati_bdd_core::step_bindings::evaluate_step_bindings;
/// let summary = evaluate_step_bindings(&[]).unwrap();
/// assert_eq!(summary.bound_steps, 0);
/// ```
pub fn evaluate_step_bindings(files: &[PathBuf]) -> Result<StepBindingSummary, String> {
    let mut uses = StepUse::new();
    let mut summary = StepBindingSummary::default();
    for file in files {
        check_feature(&parse_feature(file)?, &mut summary, &mut uses);
    }
    let index = StepIndex::of_world();
    for ((keyword, text), count) in &uses {
        let bindings = index.count(*keyword, text);
        // The debug name of a keyword is the word of the scenario: "When".
        classify_step(
            bindings,
            &format!("{keyword:?} {text}"),
            *count,
            &mut summary,
        );
    }
    summary.unbound.sort();
    summary.ambiguous.sort();
    Ok(summary)
}

fn parse_feature(path: &Path) -> Result<Feature, String> {
    Feature::parse_path(path, Default::default())
        .map_err(|e| format!("parse feature {}: {e}", path.display()))
}

fn check_feature(feature: &Feature, summary: &mut StepBindingSummary, uses: &mut StepUse) {
    if let Some(bg) = &feature.background {
        check_steps(&bg.steps, summary, uses);
    }
    for scenario in &feature.scenarios {
        check_scenario(scenario, summary, uses);
    }
    for rule in &feature.rules {
        check_rule(rule, summary, uses);
    }
}

fn check_rule(rule: &Rule, summary: &mut StepBindingSummary, uses: &mut StepUse) {
    if let Some(bg) = &rule.background {
        check_steps(&bg.steps, summary, uses);
    }
    for scenario in &rule.scenarios {
        check_scenario(scenario, summary, uses);
    }
}

fn check_scenario(scenario: &Scenario, summary: &mut StepBindingSummary, uses: &mut StepUse) {
    summary.scenario_count += 1;
    let rows = example_rows(scenario);
    if rows.is_empty() {
        check_steps(&scenario.steps, summary, uses);
        return;
    }
    for row in rows {
        let expanded = expand_scenario_steps(&scenario.steps, &row);
        check_steps(&expanded, summary, uses);
    }
}

fn expand_scenario_steps(steps: &[Step], row: &[(String, String)]) -> Vec<Step> {
    steps.iter().map(|step| expand_step(step, row)).collect()
}

fn example_rows(scenario: &Scenario) -> Vec<Vec<(String, String)>> {
    let mut rows = Vec::new();
    for example in &scenario.examples {
        let Some(table) = &example.table else {
            continue;
        };
        let Some((headers, body)) = table.rows.split_first() else {
            continue;
        };
        append_example_body(headers, body, &mut rows);
    }
    rows
}

fn append_example_body(
    headers: &[String],
    body: &[Vec<String>],
    rows: &mut Vec<Vec<(String, String)>>,
) {
    for values in body {
        let pairs = headers
            .iter()
            .cloned()
            .zip(values.iter().cloned())
            .collect();
        rows.push(pairs);
    }
}

fn expand_step(step: &Step, row: &[(String, String)]) -> Step {
    let mut expanded = step.clone();
    for (header, value) in row {
        let placeholder = format!("<{header}>");
        expanded.value = expanded.value.replace(&placeholder, value);
    }
    expanded
}

/// Many scenarios have the same step, thus each text is searched one time.
fn check_steps(steps: &[Step], summary: &mut StepBindingSummary, uses: &mut StepUse) {
    summary.step_count += steps.len();
    for step in steps {
        *uses.entry((step.ty, step.value.clone())).or_default() += 1;
    }
}

fn classify_step(bindings: usize, step: &str, uses: usize, summary: &mut StepBindingSummary) {
    match bindings {
        0 => {
            summary.unbound_steps += uses;
            summary.unbound.push(step.to_owned());
        }
        1 => summary.bound_steps += uses,
        _ => {
            summary.ambiguous_steps += uses;
            summary.ambiguous.push(step.to_owned());
        }
    }
}
