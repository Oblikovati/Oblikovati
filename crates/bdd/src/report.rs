// SPDX-License-Identifier: GPL-2.0-only
//! Structured `OBK_BDD_REPORTS` report writer compatible with `tools/bdd/behavior_cli.py` (#4301).

use crate::{areas::BddArea, input::RecordedInput};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Machine-readable black-box BDD execution summary written under `OBK_BDD_REPORTS`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BddRunReport {
    pub schema_version: u32,
    pub area: String,
    pub feature_path: String,
    pub scenario_filter: Option<String>,
    pub passed_steps: usize,
    pub failed_steps: usize,
    pub skipped_steps: usize,
    pub parsing_errors: usize,
    pub binary_path: String,
    pub provenance_entries: Vec<RecordedInput>,
}

/// Per-target execution outcome used to emit `cucumber.json` and aggregate area summaries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BddScenarioOutcome {
    pub feature_path: String,
    pub scenario_name: String,
    pub passed_steps: usize,
    pub failed_steps: usize,
    pub skipped_steps: usize,
    pub parsing_errors: usize,
}

/// Input parameters for constructing a [`BddRunReport`] summary.
///
/// # Example
/// ```
/// use oblikovati_bdd::{BddArea, BddRunReport, BddRunReportInput};
/// use std::path::Path;
/// let input = BddRunReportInput {
///     area: BddArea::Sketch,
///     feature_path: Path::new("a.feature"),
///     scenario_filter: None,
///     passed_steps: 1,
///     failed_steps: 0,
///     skipped_steps: 0,
///     parsing_errors: 0,
///     binary_path: Path::new("oblikovati"),
///     provenance_entries: Vec::new(),
/// };
/// assert!(BddRunReport::new(input).passed());
/// ```
#[derive(Clone, Debug)]
pub struct BddRunReportInput<'a> {
    pub area: BddArea,
    pub feature_path: &'a Path,
    pub scenario_filter: Option<&'a str>,
    pub passed_steps: usize,
    pub failed_steps: usize,
    pub skipped_steps: usize,
    pub parsing_errors: usize,
    pub binary_path: &'a Path,
    pub provenance_entries: Vec<RecordedInput>,
}

impl BddRunReport {
    /// Construct a version-1 black-box run summary report from `input`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::{BddArea, BddRunReport, BddRunReportInput};
    /// use std::path::Path;
    /// let r = BddRunReport::new(BddRunReportInput {
    ///     area: BddArea::Sketch,
    ///     feature_path: Path::new("a.feature"),
    ///     scenario_filter: None,
    ///     passed_steps: 1,
    ///     failed_steps: 0,
    ///     skipped_steps: 0,
    ///     parsing_errors: 0,
    ///     binary_path: Path::new("oblikovati"),
    ///     provenance_entries: vec![],
    /// });
    /// assert!(r.passed());
    /// ```
    pub fn new(input: BddRunReportInput<'_>) -> Self {
        Self {
            schema_version: 1,
            area: input.area.as_str().to_owned(),
            feature_path: input.feature_path.to_string_lossy().into_owned(),
            scenario_filter: input.scenario_filter.map(str::to_owned),
            passed_steps: input.passed_steps,
            failed_steps: input.failed_steps,
            skipped_steps: input.skipped_steps,
            parsing_errors: input.parsing_errors,
            binary_path: input.binary_path.to_string_lossy().into_owned(),
            provenance_entries: input.provenance_entries,
        }
    }

    /// True iff at least one step passed and zero steps failed, skipped, or failed parsing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::{BddArea, BddRunReport, BddRunReportInput};
    /// use std::path::Path;
    /// let r = BddRunReport::new(BddRunReportInput {
    ///     area: BddArea::Sketch,
    ///     feature_path: Path::new("a.feature"),
    ///     scenario_filter: None,
    ///     passed_steps: 0,
    ///     failed_steps: 1,
    ///     skipped_steps: 0,
    ///     parsing_errors: 0,
    ///     binary_path: Path::new("oblikovati"),
    ///     provenance_entries: vec![],
    /// });
    /// assert!(!r.passed());
    /// ```
    pub fn passed(&self) -> bool {
        self.passed_steps > 0
            && self.failed_steps == 0
            && self.skipped_steps == 0
            && self.parsing_errors == 0
    }

    /// Accumulate step counts and provenance entries from another scenario run into this summary.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::{BddArea, BddRunReport, BddRunReportInput};
    /// use std::path::Path;
    /// let make = |passed| BddRunReport::new(BddRunReportInput {
    ///     area: BddArea::Sketch,
    ///     feature_path: Path::new("a.feature"),
    ///     scenario_filter: None,
    ///     passed_steps: passed,
    ///     failed_steps: 0,
    ///     skipped_steps: 0,
    ///     parsing_errors: 0,
    ///     binary_path: Path::new("oblikovati"),
    ///     provenance_entries: vec![],
    /// });
    /// let mut total = make(2);
    /// total.merge_target(&make(3));
    /// assert_eq!(total.passed_steps, 5);
    /// ```
    pub fn merge_target(&mut self, other: &Self) {
        self.passed_steps = self.passed_steps.saturating_add(other.passed_steps);
        self.failed_steps = self.failed_steps.saturating_add(other.failed_steps);
        self.skipped_steps = self.skipped_steps.saturating_add(other.skipped_steps);
        self.parsing_errors = self.parsing_errors.saturating_add(other.parsing_errors);
        self.provenance_entries
            .extend(other.provenance_entries.iter().cloned());
    }
}

/// Read the pinned `MCAD-Scenarios` snapshot commit SHA from `current.json`.
///
/// # Example
/// ```
/// let commit = oblikovati_bdd::read_pinned_snapshot_commit();
/// assert!(!commit.is_empty());
/// ```
pub fn read_pinned_snapshot_commit() -> String {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-utilities/benchmarks/scenario-snapshots/current.json");
    std::fs::read_to_string(manifest)
        .ok()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|val| {
            val.get("snapshot_commit")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "unknown".into())
}

/// Write `report` as pretty JSON to `<report_dir>/<area>-run-summary.json`.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{BddArea, BddRunReport, BddRunReportInput, write_bdd_run_report};
/// use std::path::Path;
/// let r = BddRunReport::new(BddRunReportInput {
///     area: BddArea::Sketch,
///     feature_path: Path::new("a.feature"),
///     scenario_filter: None,
///     passed_steps: 1,
///     failed_steps: 0,
///     skipped_steps: 0,
///     parsing_errors: 0,
///     binary_path: Path::new("oblikovati"),
///     provenance_entries: vec![],
/// });
/// let _out = write_bdd_run_report(Path::new("/tmp/reports"), &r).unwrap();
/// ```
pub fn write_bdd_run_report(report_dir: &Path, report: &BddRunReport) -> Result<PathBuf, String> {
    write_pretty_json(
        report_dir,
        &format!("{}-run-summary.json", report.area),
        report,
        "BDD run report",
    )
}

/// Write `source-revision.json` recording the pinned snapshot commit and area under `report_dir`.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{BddArea, write_source_revision};
/// use std::path::Path;
/// let _out = write_source_revision(
///     Path::new("/tmp/reports"),
///     BddArea::Drawing,
///     Path::new("/scenario"),
///     "7b3150a01243379490d74d4b9b243faba1c91c33",
/// ).unwrap();
/// ```
pub fn write_source_revision(
    report_dir: &Path,
    area: BddArea,
    checkout_root: &Path,
    snapshot_commit: &str,
) -> Result<PathBuf, String> {
    let root_str = checkout_root.to_string_lossy();
    let state = serde_json::json!({
        "root": root_str,
        "revision": snapshot_commit,
    });
    let payload = serde_json::json!({
        "schema_version": 1,
        "area": area.as_str(),
        "snapshot_commit": snapshot_commit,
        "before": state,
        "after": state,
        "source_changed": false,
    });
    write_pretty_json(
        report_dir,
        "source-revision.json",
        &payload,
        "source revision report",
    )
}

/// Write a Cucumber-compatible `cucumber.json` summary of executed features/scenarios/steps.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{BddArea, BddScenarioOutcome, write_cucumber_json};
/// use std::path::Path;
/// let _out = write_cucumber_json(Path::new("/tmp/reports"), BddArea::Drawing, &[]).unwrap();
/// ```
pub fn write_cucumber_json(
    report_dir: &Path,
    area: BddArea,
    outcomes: &[BddScenarioOutcome],
) -> Result<PathBuf, String> {
    let features: Vec<serde_json::Value> = outcomes
        .iter()
        .enumerate()
        .map(|(index, outcome)| cucumber_feature_entry(area, index, outcome))
        .collect();
    write_pretty_json(report_dir, "cucumber.json", &features, "cucumber report")
}

fn cucumber_feature_entry(
    area: BddArea,
    index: usize,
    outcome: &BddScenarioOutcome,
) -> serde_json::Value {
    let steps = cucumber_steps_for_outcome(outcome);
    serde_json::json!({
        "id": format!("{}-feature-{}", area.as_str(), index + 1),
        "uri": outcome.feature_path,
        "keyword": "Feature",
        "name": outcome.feature_path,
        "elements": [{
            "id": format!("{}-scenario-{}", area.as_str(), index + 1),
            "keyword": "Scenario",
            "type": "scenario",
            "name": outcome.scenario_name,
            "steps": steps,
        }],
    })
}

fn cucumber_steps_for_outcome(outcome: &BddScenarioOutcome) -> Vec<serde_json::Value> {
    let mut steps = Vec::new();
    push_cucumber_steps(&mut steps, outcome.passed_steps, "passed");
    push_cucumber_steps(&mut steps, outcome.failed_steps, "failed");
    push_cucumber_steps(&mut steps, outcome.skipped_steps, "skipped");
    steps
}

fn push_cucumber_steps(out: &mut Vec<serde_json::Value>, count: usize, status: &str) {
    for _ in 0..count {
        let index = out.len() + 1;
        out.push(serde_json::json!({
            "keyword": "Step ",
            "name": format!("step {index}"),
            "result": { "status": status },
        }));
    }
}

fn write_pretty_json<T: Serialize>(
    report_dir: &Path,
    filename: &str,
    payload: &T,
    label: &str,
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(report_dir)
        .map_err(|e| format!("create report dir {}: {e}", report_dir.display()))?;
    let out = report_dir.join(filename);
    let json = serde_json::to_string_pretty(payload).map_err(|e| format!("encode {label}: {e}"))?;
    std::fs::write(&out, json).map_err(|e| format!("write {label} {}: {e}", out.display()))?;
    Ok(out)
}
