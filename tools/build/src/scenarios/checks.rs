// SPDX-License-Identifier: GPL-2.0-only
//! How many scenarios of each area ask for a result that no step examines (#4405).

use super::{
    ScenarioSource, describe,
    ledger::{expanded_steps, fallback_declarations, parse_feature, scenario_step_lists},
};
use crate::{archguard::unchecked_steps::UncheckedSteps, process::BuildResult};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// The missing checks of one area, for example `sketch`.
#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub(super) struct AreaChecks {
    scenarios: usize,
    /// One Then step or more has no check, thus the scenario cannot pass.
    scenarios_without_a_check: usize,
    /// The source is not valid Gherkin, thus its steps are not known.
    scenarios_with_a_source_error: usize,
    then_bindings_without_a_check: usize,
    #[serde(skip)]
    used: BTreeSet<String>,
}

/// The missing checks of all areas. Two areas can use the same binding.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub(super) struct CheckReport {
    areas: BTreeMap<String, AreaChecks>,
    then_bindings_without_a_check: usize,
    then_bindings_without_a_check_and_without_a_scenario: usize,
}

pub(super) fn check_report(
    root: &Path,
    source: &mut impl ScenarioSource,
    unchecked: &UncheckedSteps,
) -> BuildResult<CheckReport> {
    let areas = collect_area_checks(root, source, unchecked)?;
    let used: BTreeSet<&String> = areas.values().flat_map(|a| &a.used).collect();
    Ok(CheckReport {
        then_bindings_without_a_check: unchecked.len(),
        then_bindings_without_a_check_and_without_a_scenario: unchecked.len() - used.len(),
        areas,
    })
}

fn collect_area_checks(
    root: &Path,
    source: &mut impl ScenarioSource,
    unchecked: &UncheckedSteps,
) -> BuildResult<BTreeMap<String, AreaChecks>> {
    let mut areas = BTreeMap::<String, AreaChecks>::new();
    for path in source.feature_paths(root)? {
        let f = describe(root, &path, source)?;
        let bytes = source.read(&path)?;
        let area = areas.entry(f.area).or_default();
        area.add_feature(Path::new(&f.path), &bytes, unchecked)?;
    }
    if areas.is_empty() {
        let msg = "expected features/<area>/<feature>/*.feature files";
        return Err(format!("scenario root {root:?}: {msg}"));
    }
    Ok(areas)
}

impl AreaChecks {
    fn add_feature(
        &mut self,
        path: &Path,
        bytes: &[u8],
        unchecked: &UncheckedSteps,
    ) -> BuildResult<()> {
        let Ok(feature) = parse_feature(path, bytes) else {
            let count = fallback_declarations(path, bytes)?.len();
            self.scenarios += count;
            self.scenarios_with_a_source_error += count;
            return Ok(());
        };
        for (scenario, backgrounds) in scenario_step_lists(&feature) {
            self.record_scenario(scenario, &backgrounds, unchecked);
        }
        self.then_bindings_without_a_check = self.used.len();
        Ok(())
    }

    fn record_scenario(
        &mut self,
        scenario: &gherkin::Scenario,
        backgrounds: &[&gherkin::Background],
        unchecked: &UncheckedSteps,
    ) {
        let results = expanded_steps(scenario, backgrounds, gherkin::StepType::Then);
        let missing: BTreeSet<String> = results
            .iter()
            .filter_map(|step| unchecked.binding_of(step).map(str::to_owned))
            .collect();
        self.scenarios += 1;
        self.scenarios_without_a_check += usize::from(!missing.is_empty());
        self.used.extend(missing);
    }
}

#[cfg(test)]
#[path = "checks_tests.rs"]
mod tests;
