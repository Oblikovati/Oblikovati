// SPDX-License-Identifier: GPL-2.0-only
//! Structured `OBK_BDD_REPORTS` report writer compatible with `tools/bdd/behavior_cli.py`
//! and `tools/bdd/behavior_evidence.py` (#4301).

use crate::{areas::BddArea, input::RecordedInput};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    process::Command,
    sync::{Mutex, OnceLock},
};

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

/// Real Git checkout state captured before and after a BDD run for `source-revision.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutRevisionState {
    pub root: PathBuf,
    pub commit: Option<String>,
    pub dirty: Option<bool>,
}

/// Input parameters for constructing a [`BddRunReport`] summary.
///
/// # Example
/// ```
/// use oblikovati_bdd_core::{BddArea, BddRunReport, BddRunReportInput};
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
    /// use oblikovati_bdd_core::{BddArea, BddRunReport, BddRunReportInput};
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
    /// use oblikovati_bdd_core::{BddArea, BddRunReport, BddRunReportInput};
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
    /// use oblikovati_bdd_core::{BddArea, BddRunReport, BddRunReportInput};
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

/// Inspect the actual Git checkout state (`HEAD` commit SHA and `git status --porcelain` dirtiness)
/// at `checkout_root`. Returns `commit: None, dirty: None` for unversioned directories.
///
/// # Example
/// ```
/// use oblikovati_bdd_core::inspect_checkout_revision;
/// use std::path::Path;
/// let state = inspect_checkout_revision(Path::new("."));
/// assert_eq!(state.root, Path::new("."));
/// ```
pub fn inspect_checkout_revision(checkout_root: &Path) -> CheckoutRevisionState {
    let root = checkout_root.to_path_buf();
    if !root.join(".git").exists() {
        return unversioned_state(root);
    }
    let Some(commit) = git_stdout(&root, &["rev-parse", "HEAD"]) else {
        return unversioned_state(root);
    };
    let dirty = git_stdout(&root, &["status", "--porcelain", "--untracked-files=all"])
        .map(|out| !out.is_empty());
    CheckoutRevisionState {
        root,
        commit: Some(commit),
        dirty,
    }
}

fn unversioned_state(root: PathBuf) -> CheckoutRevisionState {
    CheckoutRevisionState {
        root,
        commit: None,
        dirty: None,
    }
}

fn git_stdout(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout)
        .ok()
        .map(|s| s.trim().to_owned())
}

/// Read the pinned `MCAD-Scenarios` snapshot commit SHA from `current.json`.
///
/// # Example
/// ```
/// let commit = oblikovati_bdd_core::read_pinned_snapshot_commit();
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
/// use oblikovati_bdd_core::{BddArea, BddRunReport, BddRunReportInput, write_bdd_run_report};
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
    let filename = format!("{}-run-summary.json", report.area);
    let out = report_dir.join(&filename);
    let merged = merge_existing_summary(&out, report)?;
    write_pretty_json(report_dir, &filename, &merged, "BDD run report")
}

fn merge_existing_summary(path: &Path, incoming: &BddRunReport) -> Result<BddRunReport, String> {
    if !path.is_file() {
        return Ok(incoming.clone());
    }
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("read existing {}: {e}", path.display()))?;
    let mut existing: BddRunReport = serde_json::from_str(&raw)
        .map_err(|e| format!("parse existing {}: {e}", path.display()))?;
    existing.merge_target(incoming);
    Ok(existing)
}

/// Claim `report_dir` for the current process, refusing pre-existing occupied directories from
/// unrelated prior runs (`bdd-workflow.md:153`) while allowing sibling targets in one test process.
pub fn claim_report_dir(report_dir: &Path) -> Result<(), String> {
    static CLAIMED: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    let mut claimed = CLAIMED
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let key = canonical_key(report_dir);
    if claimed.contains(&key) {
        return Ok(());
    }
    reject_occupied_dir(report_dir)?;
    std::fs::create_dir_all(report_dir)
        .map_err(|e| format!("create report dir {}: {e}", report_dir.display()))?;
    claimed.insert(canonical_key(report_dir));
    Ok(())
}

fn canonical_key(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn reject_occupied_dir(dir: &Path) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    let mut entries =
        std::fs::read_dir(dir).map_err(|e| format!("read report dir {}: {e}", dir.display()))?;
    if entries.next().is_some() {
        return Err(format!(
            "report directory {} is already occupied: expected a fresh empty OBK_BDD_REPORTS directory",
            dir.display()
        ));
    }
    Ok(())
}

/// Merge a per-target `cucumber.json` array into `<report_dir>/cucumber.json`.
pub fn merge_cucumber_json_file(report_dir: &Path, incoming: &Path) -> Result<(), String> {
    let target = report_dir.join("cucumber.json");
    let mut features = read_json_array_or_empty(&target)?;
    features.extend(read_json_array_or_empty(incoming)?);
    let body = serde_json::to_string_pretty(&features)
        .map_err(|e| format!("encode merged cucumber.json: {e}"))?;
    std::fs::write(&target, body).map_err(|e| format!("write {}: {e}", target.display()))
}

fn read_json_array_or_empty(path: &Path) -> Result<Vec<serde_json::Value>, String> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str(&raw).map_err(|e| format!("parse {} as JSON array: {e}", path.display()))
}

/// Merge a per-target `junit.xml` `<testsuites>` document into `<report_dir>/junit.xml`.
pub fn merge_junit_xml_file(report_dir: &Path, incoming: &Path) -> Result<(), String> {
    let target = report_dir.join("junit.xml");
    let new_xml = std::fs::read_to_string(incoming)
        .map_err(|e| format!("read {}: {e}", incoming.display()))?;
    if !target.is_file() {
        return std::fs::write(&target, new_xml)
            .map_err(|e| format!("write {}: {e}", target.display()));
    }
    let existing =
        std::fs::read_to_string(&target).map_err(|e| format!("read {}: {e}", target.display()))?;
    let merged = combine_junit_xml(&existing, &new_xml)?;
    std::fs::write(&target, merged).map_err(|e| format!("write {}: {e}", target.display()))
}

fn combine_junit_xml(existing: &str, incoming: &str) -> Result<String, String> {
    let close = "</testsuites>";
    let insert_at = existing
        .rfind(close)
        .ok_or_else(|| "existing junit.xml missing </testsuites> closing tag".to_owned())?;
    let body = extract_junit_inner(incoming)?;
    Ok(format!(
        "{}{}{}",
        &existing[..insert_at],
        body,
        &existing[insert_at..]
    ))
}

fn extract_junit_inner(xml: &str) -> Result<&str, String> {
    let open = xml
        .find("<testsuites")
        .ok_or_else(|| "incoming junit.xml missing <testsuites> opening tag".to_owned())?;
    let body_start = xml[open..]
        .find('>')
        .map(|off| open + off + 1)
        .ok_or_else(|| "incoming junit.xml malformed <testsuites> tag".to_owned())?;
    let body_end = xml
        .rfind("</testsuites>")
        .ok_or_else(|| "incoming junit.xml missing </testsuites> closing tag".to_owned())?;
    Ok(&xml[body_start..body_end])
}

/// Write `source-revision.json` matching `tools/bdd/behavior_evidence.py::check_source_revision`.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd_core::{CheckoutRevisionState, write_source_revision};
/// use std::path::{Path, PathBuf};
/// let state = CheckoutRevisionState {
///     root: PathBuf::from("/scenario"),
///     commit: Some("7b3150a01243379490d74d4b9b243faba1c91c33".into()),
///     dirty: Some(false),
/// };
/// let _out = write_source_revision(Path::new("/tmp/reports"), &state, &state, false).unwrap();
/// ```
pub fn write_source_revision(
    report_dir: &Path,
    before: &CheckoutRevisionState,
    after: &CheckoutRevisionState,
    source_changed: bool,
) -> Result<PathBuf, String> {
    let payload = serde_json::json!({
        "before": before,
        "after": after,
        "source_changed": source_changed,
    });
    write_pretty_json(
        report_dir,
        "source-revision.json",
        &payload,
        "source revision report",
    )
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
