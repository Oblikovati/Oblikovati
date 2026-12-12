// SPDX-License-Identifier: GPL-2.0-only
//! Real Cucumber step-binding resolution for `.feature` files against [`crate::BddWorld`].

use crate::world::BddWorld;
use cucumber::{
    World as _,
    gherkin::{Feature, Rule, Scenario, Step},
    step::Collection,
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

const MAX_UNBOUND_SAMPLES: usize = 50;

/// Aggregate step-binding counts produced by matching parsed Gherkin steps against `BddWorld`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepBindingSummary {
    pub scenario_count: usize,
    pub step_count: usize,
    pub bound_steps: usize,
    pub unbound_steps: usize,
    pub ambiguous_steps: usize,
    pub sample_unbound_steps: Vec<String>,
}

/// Evaluate real step bindings for all `files` against `BddWorld::collection()`.
///
/// # Example
/// ```
/// use oblikovati_bdd::step_bindings::evaluate_step_bindings;
/// let summary = evaluate_step_bindings(&[]).unwrap();
/// assert_eq!(summary.bound_steps, 0);
/// ```
pub fn evaluate_step_bindings(files: &[PathBuf]) -> Result<StepBindingSummary, String> {
    let collection = BddWorld::collection();
    evaluate_step_bindings_with(files, &collection)
}

/// Evaluate step bindings for `files` against a supplied Cucumber [`Collection`].
///
/// # Example
/// ```
/// use cucumber::step::Collection;
/// use oblikovati_bdd::{BddWorld, step_bindings::evaluate_step_bindings_with};
/// let summary = evaluate_step_bindings_with(&[], &Collection::<BddWorld>::new()).unwrap();
/// assert_eq!(summary.step_count, 0);
/// ```
pub fn evaluate_step_bindings_with(
    files: &[PathBuf],
    collection: &Collection<BddWorld>,
) -> Result<StepBindingSummary, String> {
    let mut summary = StepBindingSummary::default();
    let mut samples = BTreeSet::new();
    for file in files {
        let feature = parse_feature(file)?;
        check_feature(&feature, collection, &mut summary, &mut samples);
    }
    summary.sample_unbound_steps = samples.into_iter().take(MAX_UNBOUND_SAMPLES).collect();
    Ok(summary)
}

fn parse_feature(path: &Path) -> Result<Feature, String> {
    Feature::parse_path(path, Default::default())
        .map_err(|e| format!("parse feature {}: {e}", path.display()))
}

fn check_feature(
    feature: &Feature,
    collection: &Collection<BddWorld>,
    summary: &mut StepBindingSummary,
    samples: &mut BTreeSet<String>,
) {
    if let Some(bg) = &feature.background {
        check_steps(&bg.steps, collection, summary, samples);
    }
    for scenario in &feature.scenarios {
        check_scenario(scenario, collection, summary, samples);
    }
    for rule in &feature.rules {
        check_rule(rule, collection, summary, samples);
    }
}

fn check_rule(
    rule: &Rule,
    collection: &Collection<BddWorld>,
    summary: &mut StepBindingSummary,
    samples: &mut BTreeSet<String>,
) {
    if let Some(bg) = &rule.background {
        check_steps(&bg.steps, collection, summary, samples);
    }
    for scenario in &rule.scenarios {
        check_scenario(scenario, collection, summary, samples);
    }
}

fn check_scenario(
    scenario: &Scenario,
    collection: &Collection<BddWorld>,
    summary: &mut StepBindingSummary,
    samples: &mut BTreeSet<String>,
) {
    summary.scenario_count += 1;
    let rows = example_rows(scenario);
    if rows.is_empty() {
        check_steps(&scenario.steps, collection, summary, samples);
        return;
    }
    for row in rows {
        let expanded = expand_scenario_steps(&scenario.steps, &row);
        check_steps(&expanded, collection, summary, samples);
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

fn check_steps(
    steps: &[Step],
    collection: &Collection<BddWorld>,
    summary: &mut StepBindingSummary,
    samples: &mut BTreeSet<String>,
) {
    for step in steps {
        classify_step(step, collection, summary, samples);
    }
}

fn classify_step(
    step: &Step,
    collection: &Collection<BddWorld>,
    summary: &mut StepBindingSummary,
    samples: &mut BTreeSet<String>,
) {
    summary.step_count += 1;
    match collection.find(step) {
        Ok(Some(_)) => summary.bound_steps += 1,
        Ok(None) => {
            summary.unbound_steps += 1;
            record_unbound_sample(step, samples);
        }
        Err(_) => {
            summary.ambiguous_steps += 1;
            record_unbound_sample(step, samples);
        }
    }
}

fn record_unbound_sample(step: &Step, samples: &mut BTreeSet<String>) {
    if samples.len() < MAX_UNBOUND_SAMPLES {
        samples.insert(format!("{}{}", step.keyword, step.value));
    }
}
