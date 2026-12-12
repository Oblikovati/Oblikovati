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

impl BddRunReport {
    /// Construct a version-1 black-box run summary report for `area`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::{BddArea, BddRunReport};
    /// use std::path::Path;
    /// let r = BddRunReport::new(BddArea::Sketch, Path::new("a.feature"), None, 1, 0, 0, 0, Path::new("oblikovati"), vec![]);
    /// assert!(r.passed());
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        area: BddArea,
        feature_path: &Path,
        scenario_filter: Option<&str>,
        passed_steps: usize,
        failed_steps: usize,
        skipped_steps: usize,
        parsing_errors: usize,
        binary_path: &Path,
        provenance_entries: Vec<RecordedInput>,
    ) -> Self {
        Self {
            schema_version: 1,
            area: area.as_str().to_owned(),
            feature_path: feature_path.to_string_lossy().into_owned(),
            scenario_filter: scenario_filter.map(str::to_owned),
            passed_steps,
            failed_steps,
            skipped_steps,
            parsing_errors,
            binary_path: binary_path.to_string_lossy().into_owned(),
            provenance_entries,
        }
    }

    /// True iff at least one step passed and zero steps failed, skipped, or failed parsing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::{BddArea, BddRunReport};
    /// use std::path::Path;
    /// let r = BddRunReport::new(BddArea::Sketch, Path::new("a.feature"), None, 0, 1, 0, 0, Path::new("oblikovati"), vec![]);
    /// assert!(!r.passed());
    /// ```
    pub fn passed(&self) -> bool {
        self.passed_steps > 0
            && self.failed_steps == 0
            && self.skipped_steps == 0
            && self.parsing_errors == 0
    }
}

/// Write `report` as pretty JSON to `<report_dir>/<area>-run-summary.json`.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{BddArea, BddRunReport, write_bdd_run_report};
/// use std::path::Path;
/// let r = BddRunReport::new(BddArea::Sketch, Path::new("a.feature"), None, 1, 0, 0, 0, Path::new("oblikovati"), vec![]);
/// let _out = write_bdd_run_report(Path::new("/tmp/reports"), &r).unwrap();
/// ```
pub fn write_bdd_run_report(report_dir: &Path, report: &BddRunReport) -> Result<PathBuf, String> {
    std::fs::create_dir_all(report_dir)
        .map_err(|e| format!("create report dir {}: {e}", report_dir.display()))?;
    let out = report_dir.join(format!("{}-run-summary.json", report.area));
    let json =
        serde_json::to_string_pretty(report).map_err(|e| format!("encode BDD run report: {e}"))?;
    std::fs::write(&out, json)
        .map_err(|e| format!("write BDD run report {}: {e}", out.display()))?;
    Ok(out)
}
