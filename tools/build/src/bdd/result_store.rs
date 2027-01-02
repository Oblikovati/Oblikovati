// SPDX-License-Identifier: GPL-2.0-only
//! The live results that all worktrees share, by commit and scenario revision (#4429).
//!
//! Each run adds one file, thus two worktrees can write at the same time without a lock. The files
//! of one commit together are its history, because a scenario can pass in one run and fail in the
//! next one.

use super::{
    args::FeatureChoice,
    summary::{PlannedScenario, Results, ScenarioResult, read_json},
};
use crate::process::BuildResult;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const FOLDER: &str = "oblikovati-bdd-results";

/// The results of each scenario by feature and source line, the oldest one first.
pub(super) type History = BTreeMap<(String, u64), Vec<ScenarioResult>>;

/// The results of one run.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(super) struct StoredRun {
    /// The features that the user selected: "sketch/fillet", or "sketch" for all of the area.
    pub(super) selection: Vec<String>,
    pub(super) scenario: Option<String>,
    /// All scenarios of the selection. A serial run does not know them, thus it has none.
    pub(super) plan: Vec<PlannedScenario>,
    pub(super) results: Vec<StoredResult>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct StoredResult {
    feature: String,
    line: u64,
    #[serde(flatten)]
    result: ScenarioResult,
}

/// Example: `stored_results(&results)` gives the `results` field of a [`StoredRun`].
pub(super) fn stored_results(results: &Results) -> Vec<StoredResult> {
    let entry = |((feature, line), result): (&(String, u64), &ScenarioResult)| StoredResult {
        feature: feature.clone(),
        line: *line,
        result: result.clone(),
    };
    results.iter().map(entry).collect()
}

/// The runs of one commit with one revision of the scenarios.
pub(super) struct ResultStore {
    folder: PathBuf,
}

impl ResultStore {
    /// `common` is the Git folder that all worktrees share.
    pub(super) fn new(common: &Path, commit: &str, scenarios: &str) -> Self {
        let folder = common.join(FOLDER).join(commit).join(scenarios);
        Self { folder }
    }

    /// Add a run. A reader never sees a part of the file, because the last step gives its name.
    pub(super) fn add(&self, run: &StoredRun) -> BuildResult<PathBuf> {
        let refusal = |cause: std::io::Error| format!("store {}: {cause}", self.folder.display());
        fs::create_dir_all(&self.folder).map_err(refusal)?;
        let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%S%.9f");
        let name = format!("{stamp}-p{}", std::process::id());
        let (partial, complete) = (
            self.folder.join(format!("{name}.partial")),
            self.folder.join(format!("{name}.json")),
        );
        let text = serde_json::to_string(run).map_err(|cause| format!("encode run: {cause}"))?;
        fs::write(&partial, text).map_err(refusal)?;
        fs::rename(&partial, &complete).map_err(refusal)?;
        Ok(complete)
    }

    /// All runs, the oldest one first; a commit without a run has none.
    pub(super) fn runs(&self) -> BuildResult<Vec<StoredRun>> {
        if !self.folder.is_dir() {
            return Ok(Vec::new());
        }
        let refusal = |cause: std::io::Error| format!("read {}: {cause}", self.folder.display());
        let entries = fs::read_dir(&self.folder).map_err(refusal)?;
        let paths = entries.map(|entry| entry.map(|found| found.path()));
        let mut paths: Vec<PathBuf> = paths.collect::<Result<_, _>>().map_err(refusal)?;
        paths.retain(|path| path.extension().is_some_and(|kind| kind == "json"));
        paths.sort();
        paths.iter().map(|path| read_run(path)).collect()
    }
}

fn read_run(path: &Path) -> BuildResult<StoredRun> {
    serde_json::from_value(read_json(path)?)
        .map_err(|cause| format!("stored run {}: {cause}", path.display()))
}

pub(super) fn history_of(runs: &[StoredRun]) -> History {
    let mut history = History::new();
    for stored in runs.iter().flat_map(|run| &run.results) {
        let key = (stored.feature.clone(), stored.line);
        history.entry(key).or_default().push(stored.result.clone());
    }
    history
}

/// The last result of each scenario.
pub(super) fn last_results(history: &History) -> Results {
    let last = |(key, results): (&(String, u64), &Vec<ScenarioResult>)| {
        results.last().map(|result| (key.clone(), result.clone()))
    };
    history.iter().filter_map(last).collect()
}

pub(super) fn selection_name(choice: &FeatureChoice) -> String {
    let area = choice.area.as_str();
    match &choice.feature {
        Some(feature) => format!("{area}/{}", feature.trim_matches('/')),
        None => area.to_owned(),
    }
}

/// The scenarios that `selection` contains, when the runs know all of them.
pub(super) fn known_plan(
    runs: &[StoredRun],
    selection: &[String],
    text: Option<&str>,
) -> Option<Vec<PlannedScenario>> {
    let parts = selection.iter().map(|wanted| part_plan(runs, wanted, text));
    let parts: Vec<Vec<PlannedScenario>> = parts.collect::<Option<_>>()?;
    Some(parts.concat())
}

fn part_plan(runs: &[StoredRun], wanted: &str, text: Option<&str>) -> Option<Vec<PlannedScenario>> {
    let text = text.map(|text| text.trim().to_ascii_lowercase());
    let known = runs.iter().filter(|run| run.scenario.is_none());
    let mut plans = known.map(|run| planned_below(run, wanted));
    let mut plan = plans.find(|plan| !plan.is_empty())?;
    plan.retain(|one| {
        let name = one.name.to_ascii_lowercase();
        text.as_deref().is_none_or(|text| name.contains(text))
    });
    (!plan.is_empty()).then_some(plan)
}

/// A run of a complete area also knows each feature of the area.
fn planned_below(run: &StoredRun, wanted: &str) -> Vec<PlannedScenario> {
    if !run.selection.iter().any(|known| is_below(wanted, known)) {
        return Vec::new();
    }
    let plan = run.plan.iter();
    let inside = plan.filter(|one| {
        let path = one.feature.trim_start_matches("features/");
        is_below(path, wanted)
    });
    inside.cloned().collect()
}

/// "sketch/fillet/scenario.feature" is below "sketch/fillet", and "sketch/fillet-3d" is not.
fn is_below(path: &str, folder: &str) -> bool {
    let rest = path.strip_prefix(folder);
    rest.is_some_and(|rest| matches!(rest, "" | ".feature") || rest.starts_with('/'))
}

#[cfg(test)]
#[path = "result_store_tests.rs"]
mod tests;
