// SPDX-License-Identifier: GPL-2.0-only
//! One queue of scenarios for the jobs of `cargo xtask bdd run --jobs` (#4429).
//!
//! Each job is a process with its own display. All jobs make the same plan from the pinned source,
//! and a job claims the next scenario with a new file. A slow scenario thus holds only one job,
//! where fixed parts would leave the other jobs without work.

use crate::{
    BddArea, BddRunReport, cucumber_runner::ScenarioChoice, discover_features, report, snapshot,
};
use cucumber::{
    feature::Ext as _,
    gherkin::{Feature, Scenario},
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{File, OpenOptions},
    io::ErrorKind,
    path::{Path, PathBuf},
};

/// The folder of the queue; `cargo xtask bdd run` writes `features.json` in it.
const QUEUE: &str = "OBK_BDD_QUEUE";

/// A feature that the user selected; without a name it is the complete area.
#[derive(Debug, Deserialize)]
pub(crate) struct SelectedFeature {
    pub area: String,
    pub feature: Option<String>,
}

/// One scenario, or one example of an outline.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct QueuedScenario {
    #[serde(skip)]
    pub area: BddArea,
    #[serde(skip)]
    pub source: PathBuf,
    /// The path in the scenario source: "features/sketch/fillet/scenario.feature".
    pub feature: String,
    pub line: usize,
    pub name: String,
}

/// A scenario with a stored result of this commit; the command adds that result to the summary.
#[derive(Debug, Deserialize)]
pub(crate) struct KnownScenario {
    pub feature: String,
    pub line: usize,
}

/// Run scenarios of the queue in `OBK_BDD_QUEUE` until no scenario is left.
///
/// # Example
/// ```no_run
/// oblikovati_bdd::run_queued_scenarios().unwrap();
/// ```
pub fn run_queued_scenarios() -> Result<(), String> {
    let folder = required_folder(QUEUE)?;
    let reports = required_folder("OBK_BDD_REPORTS")?;
    let root = snapshot::resolve_verified_root()?;
    let before = report::inspect_checkout_revision(&root);
    let text = std::env::var("OBK_BDD_SCENARIO").ok();
    let plan = plan_scenarios(
        &root,
        &read_list(&folder, "features.json")?,
        text.as_deref(),
    )?;
    publish_plan(&folder, &plan)?;
    let known: Vec<KnownScenario> = read_list(&folder, "known.json")?;
    let plan = without_known(plan, &known);
    let mut failed = 0;
    while let Some(index) = claim_next(&folder, plan.len())? {
        failed += usize::from(!run_one(&plan[index], text.as_deref(), &reports)?);
    }
    let after = report::inspect_checkout_revision(&root);
    report::write_source_revision(&reports, &before, &after, before != after)?;
    match (before == after, failed) {
        (false, _) => Err(format!("scenario source {} changed", root.display())),
        (true, 0) => Ok(()),
        (true, _) => Err(format!("{failed} scenario(s) of this job failed")),
    }
}

fn required_folder(variable: &str) -> Result<PathBuf, String> {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|folder| folder.is_dir())
        .ok_or_else(|| format!("{variable}: expected a folder from `cargo xtask bdd run --jobs`"))
}

/// The published plan has all scenarios; the claims count only the ones that must run.
pub(crate) fn without_known(
    mut plan: Vec<QueuedScenario>,
    known: &[KnownScenario],
) -> Vec<QueuedScenario> {
    plan.retain(|one| {
        let is_same = |old: &KnownScenario| old.feature == one.feature && old.line == one.line;
        !known.iter().any(is_same)
    });
    plan
}

fn read_list<T: serde::de::DeserializeOwned>(folder: &Path, name: &str) -> Result<Vec<T>, String> {
    let path = folder.join(name);
    let text = std::fs::read_to_string(&path)
        .map_err(|cause| format!("read {}: {cause}", path.display()))?;
    serde_json::from_str(&text).map_err(|cause| format!("parse {}: {cause}", path.display()))
}

/// The scenarios of all selected features, in the order of the source.
pub(crate) fn plan_scenarios(
    root: &Path,
    selection: &[SelectedFeature],
    text: Option<&str>,
) -> Result<Vec<QueuedScenario>, String> {
    let mut plan: Vec<QueuedScenario> = Vec::new();
    for selected in selection {
        let area = BddArea::parse(&selected.area)?;
        for source in selected_sources(root, area, selected.feature.as_deref())? {
            // An area and a feature of it select the same file two times.
            if plan.iter().all(|known| known.source != source) {
                plan.extend(scenarios_of(root, area, &source, text)?);
            }
        }
    }
    Ok(plan)
}

fn selected_sources(
    root: &Path,
    area: BddArea,
    feature: Option<&str>,
) -> Result<Vec<PathBuf>, String> {
    let found = crate::resolve_feature_path(root, area, feature);
    crate::require_known_feature(root, area, feature, &found)?;
    crate::report_missing_fixtures(area, root, &found)?;
    discover_features(&found)
}

fn scenarios_of(
    root: &Path,
    area: BddArea,
    source: &Path,
    text: Option<&str>,
) -> Result<Vec<QueuedScenario>, String> {
    let name = source.strip_prefix(root).unwrap_or(source);
    let choice = choice_of(text, None);
    let all = expanded_scenarios(source)?.into_iter();
    let selected = all.filter(|scenario| choice.accepts_name(&scenario.name));
    let queued = selected.map(|scenario| QueuedScenario {
        area,
        source: source.to_path_buf(),
        feature: name.to_string_lossy().replace('\\', "/"),
        line: scenario.position.line,
        name: scenario.name,
    });
    Ok(queued.collect())
}

fn choice_of(text: Option<&str>, line: Option<usize>) -> ScenarioChoice {
    ScenarioChoice {
        text: text.map(str::to_owned),
        shard: None,
        line,
    }
}

/// The scenarios of a file as the runner sees them: one for each example of an outline.
fn expanded_scenarios(source: &Path) -> Result<Vec<Scenario>, String> {
    let refusal = |cause: String| format!("feature {}: {cause}", source.display());
    let feature = Feature::parse_path(source, Default::default())
        .map_err(|cause| refusal(cause.to_string()))?
        .expand_examples()
        .map_err(|cause| refusal(cause.to_string()))?;
    let in_rules = feature.rules.into_iter().flat_map(|rule| rule.scenarios);
    Ok(feature.scenarios.into_iter().chain(in_rules).collect())
}

/// Each job has the same plan. The command compares it with the results to find a lost scenario.
fn publish_plan(folder: &Path, plan: &[QueuedScenario]) -> Result<(), String> {
    let path = folder.join("plan.json");
    let Some(file) = create_once(&path)? else {
        return Ok(());
    };
    serde_json::to_writer_pretty(file, plan)
        .map_err(|cause| format!("write {}: {cause}", path.display()))
}

/// Take the first scenario that no job has; only one process can make its file.
pub(crate) fn claim_next(folder: &Path, count: usize) -> Result<Option<usize>, String> {
    for index in 0..count {
        if create_once(&folder.join(format!("claim-{index:05}")))?.is_some() {
            return Ok(Some(index));
        }
    }
    Ok(None)
}

fn create_once(path: &Path) -> Result<Option<File>, String> {
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(file) => Ok(Some(file)),
        Err(cause) if cause.kind() == ErrorKind::AlreadyExists => Ok(None),
        Err(cause) => Err(format!("create {}: {cause}", path.display())),
    }
}

/// Run one scenario and add its result to the reports of this job. A failure gives `false`.
fn run_one(scenario: &QueuedScenario, text: Option<&str>, reports: &Path) -> Result<bool, String> {
    let choice = choice_of(text, Some(scenario.line));
    let binary = crate::resolve_oblikovati_binary().unwrap_or_default();
    let source = &scenario.source;
    let run = crate::execute_area_run(scenario.area, source, &choice, Some(reports), &binary)?;
    let run_report: &BddRunReport = &run.report;
    report::write_bdd_run_report(reports, run_report)?;
    Ok(run.error.is_none())
}
