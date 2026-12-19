// SPDX-License-Identifier: GPL-2.0-only
//! Dedicated black-box Tier-3 BDD runner for Oblikovati (`oblikovati-bdd`).
//!
//! Strictly depends ONLY on `oblikovati-api` (zero white-box workspace or kernel dependencies).
//! Restores and verifies the pinned `MCAD-Scenarios` snapshot via `tools/bdd/verify_snapshot.py`,
//! spawns the real live native `oblikovati` window (`--automation-listen`), drives it through
//! real native OS input (X11 XTest / Win32 / macOS Quartz and OS accessibility) and typed
//! [`oblikovati_api::client::Client`] calls, waits via bounded [`pump_until`], and captures real
//! Vulkan framebuffers.
#![cfg_attr(test, allow(unused_crate_dependencies))]

pub mod a11y;
mod a11y_macos;
pub mod areas;
mod binary_locator;
pub mod driver;
mod driver_transport;
pub mod input;
pub mod input_actions;
pub mod input_platform;
mod input_platform_scripts;
#[cfg(target_os = "linux")]
mod input_wayland;
mod process_pool;
pub mod report;
pub mod snapshot;
pub mod step_bindings;
pub mod steps;
pub mod wait;
pub mod world;
mod world_widgets;

#[cfg(test)]
mod a11y_tests;
#[cfg(test)]
mod binary_locator_tests;
#[cfg(test)]
mod report_tests;
#[cfg(test)]
mod unit_tests;

pub use a11y::{
    A11yNode, collect_accessible_text, find_widget_by_name, parse_a11y_tree_json,
    query_accessible_widgets, query_atspi_widgets,
};
pub use areas::{
    BddArea, PortedScenario, StepBindingDiagnostic, discover_features, resolve_feature_path,
};
pub use driver::{AppProcess, LaunchMode, WireCaller, resolve_oblikovati_binary};
pub use input::{
    InputChannelProvenance, InputProvenanceLedger, NativeOsInput, OsWindowInfo, RecordedInput,
};
pub use input_actions::{
    KEYSYM_ALT_L, KEYSYM_BACKSPACE, KEYSYM_CONTROL_L, KEYSYM_DELETE, KEYSYM_ESCAPE, KEYSYM_RETURN,
    KEYSYM_SHIFT_L, KEYSYM_TAB, ascii_to_keysym, interpolate_drag_points, named_key_keysym,
};
pub use input_platform::{
    PointerAction, dispatch_drag, dispatch_key_combo, dispatch_pointer_action, dispatch_scroll,
    dispatch_type_text,
};
pub use report::{
    BddRunReport, BddRunReportInput, CheckoutRevisionState, inspect_checkout_revision,
    read_pinned_snapshot_commit, write_bdd_run_report, write_source_revision,
};
pub use snapshot::{is_strict_pinned, resolve_verified_root};
pub use step_bindings::{StepBindingSummary, evaluate_step_bindings, evaluate_step_bindings_with};
pub use wait::{PumpOutcome, PumpTimeoutError, pump_until};
pub use world::{
    AssemblyBddState, BddWorld, DrawingBddState, PartBddState, ShellBddState, SketchBddState,
};

use cucumber::{
    World as _, WriterExt as _,
    gherkin::{Feature, Scenario},
    writer::{self, Stats},
};
use std::{
    fs::File,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Run all ported pinned `MCAD-Scenarios` for `area`, enforcing `OBK_BDD_REQUIRE_PINNED=1`.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{BddArea, run_area_scenarios};
/// run_area_scenarios(BddArea::Sketch).unwrap();
/// ```
pub fn run_area_scenarios(area: BddArea) -> Result<(), String> {
    let feature_filter = std::env::var("OBK_BDD_FEATURE").ok();
    run_area_scenarios_for(area, feature_filter.as_deref())
}

/// Run all scenarios in one pinned `feature_rel` file under `area` against the live `oblikovati` binary.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{BddArea, run_area_feature_scenarios};
/// run_area_feature_scenarios(BddArea::Drawing, "sheets/sheets.feature").unwrap();
/// ```
pub fn run_area_feature_scenarios(area: BddArea, feature_rel: &str) -> Result<(), String> {
    if let Ok(explicit) = std::env::var("OBK_BDD_FEATURE")
        && !explicit.trim().is_empty()
        && explicit.trim() != feature_rel
    {
        return Ok(());
    }
    run_area_scenarios_for(area, Some(feature_rel))
}

fn run_area_scenarios_for(area: BddArea, feature_filter: Option<&str>) -> Result<(), String> {
    let checkout_root = snapshot::resolve_verified_root()?;
    let before = inspect_checkout_revision(&checkout_root);
    let scenario_filter = std::env::var("OBK_BDD_SCENARIO").ok();
    let report_dir = std::env::var_os("OBK_BDD_REPORTS").map(PathBuf::from);
    let area_dir = resolve_feature_path(&checkout_root, area, feature_filter);
    ensure_features_present(area, &area_dir)?;
    let targets = selected_ported_targets(&area_dir, area, scenario_filter.as_deref())?;
    let bin = resolve_oblikovati_binary().unwrap_or_default();
    let run = execute_area_run(
        area,
        &area_dir,
        scenario_filter.as_deref(),
        &targets,
        report_dir.as_deref(),
        &bin,
    )?;
    let after = inspect_checkout_revision(&checkout_root);
    finalize_area_reports(report_dir.as_deref(), &run.report, &before, &after)?;
    run.error.map_or(Ok(()), Err)
}

fn finalize_area_reports(
    report_dir: Option<&Path>,
    summary: &BddRunReport,
    before: &CheckoutRevisionState,
    after: &CheckoutRevisionState,
) -> Result<(), String> {
    let source_changed = before != after;
    maybe_write_area_reports(report_dir, summary, before, after, source_changed)?;
    if source_changed {
        return Err(format!(
            "BDD scenario source checkout {} changed during run (before={before:?}, after={after:?}); results are invalid",
            before.root.display()
        ));
    }
    Ok(())
}

/// Run the fast step-binding diagnostic for `area`, writing `step-bindings.json` to `OBK_BDD_REPORTS`.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{BddArea, run_area_step_diagnostic};
/// let _diag = run_area_step_diagnostic(BddArea::Sketch).unwrap();
/// ```
pub fn run_area_step_diagnostic(area: BddArea) -> Result<StepBindingDiagnostic, String> {
    let checkout_root = snapshot::resolve_verified_root()?;
    let feature_filter = std::env::var("OBK_BDD_FEATURE").ok();
    let report_dir = std::env::var_os("OBK_BDD_REPORTS").map(PathBuf::from);
    let source = resolve_feature_path(&checkout_root, area, feature_filter.as_deref());
    areas::write_step_binding_diagnostic(area, &checkout_root, &source, report_dir.as_deref())
}

fn ensure_features_present(area: BddArea, dir: &Path) -> Result<(), String> {
    let features = discover_features(dir)?;
    if features.is_empty() {
        return Err(format!(
            "BDD area {}: no .feature files found under {}",
            area.as_str(),
            dir.display()
        ));
    }
    Ok(())
}

fn selected_ported_targets(
    area_dir: &Path,
    area: BddArea,
    scenario_filter: Option<&str>,
) -> Result<Vec<(PathBuf, String)>, String> {
    let needle = scenario_filter
        .filter(|s| !s.trim().is_empty())
        .map(str::to_ascii_lowercase);
    if area == BddArea::Drawing {
        return Ok(needle
            .map(|n| vec![(PathBuf::new(), n)])
            .unwrap_or_default());
    }
    let mut out = Vec::new();
    for entry in area.ported_scenarios() {
        if let Some(target) = resolve_ported_entry(area_dir, area, entry, needle.as_deref())? {
            out.push(target);
        }
    }
    if out.is_empty() {
        return Err(format!(
            "BDD area {}: no ported scenarios matched {scenario_filter:?}",
            area.as_str()
        ));
    }
    Ok(out)
}

fn resolve_ported_entry(
    area_dir: &Path,
    area: BddArea,
    entry: &PortedScenario,
    needle: Option<&str>,
) -> Result<Option<(PathBuf, String)>, String> {
    if needle.is_some_and(|n| !entry.scenario_name.to_ascii_lowercase().contains(n)) {
        return Ok(None);
    }
    let path = if area_dir.is_file() {
        if !area_dir.ends_with(entry.feature_rel) {
            return Ok(None);
        }
        area_dir.to_path_buf()
    } else {
        area_dir.join(entry.feature_rel)
    };
    if !path.is_file() {
        return Err(format!(
            "pinned feature missing for {}: {}",
            area.as_str(),
            path.display()
        ));
    }
    Ok(Some((
        canonical_or_owned(&path),
        entry.scenario_name.to_owned(),
    )))
}

struct AreaRunResult {
    report: BddRunReport,
    error: Option<String>,
}

pub(crate) struct CucumberRunStats {
    pub passed_steps: usize,
    pub failed_steps: usize,
    pub skipped_steps: usize,
    pub parsing_errors: usize,
    pub execution_has_failed: bool,
}

fn execute_area_run(
    area: BddArea,
    area_dir: &Path,
    scenario_filter: Option<&str>,
    targets: &[(PathBuf, String)],
    report_dir: Option<&Path>,
    binary_path: &Path,
) -> Result<AreaRunResult, String> {
    let provenance_err = Arc::new(Mutex::new(None));
    let recorded_provenance = Arc::new(Mutex::new(Vec::new()));
    let stats = run_cucumber_targets(
        area_dir,
        targets,
        report_dir,
        &provenance_err,
        &recorded_provenance,
    )?;
    let entries = take_recorded_provenance(&recorded_provenance);
    let report = build_run_report(
        area,
        area_dir,
        scenario_filter,
        &stats,
        binary_path,
        entries,
    );
    let error = take_provenance_error(&provenance_err)
        .or_else(|| validate_cucumber_outcome(area, &stats).err());
    Ok(AreaRunResult { report, error })
}

pub(crate) fn run_cucumber_targets(
    feature_root: &Path,
    targets: &[(PathBuf, String)],
    report_dir: Option<&Path>,
    provenance_err: &Arc<Mutex<Option<String>>>,
    recorded_provenance: &Arc<Mutex<Vec<RecordedInput>>>,
) -> Result<CucumberRunStats, String> {
    let target_list: Vec<(PathBuf, String)> = targets
        .iter()
        .map(|(p, name)| (canonical_or_owned(p), name.clone()))
        .collect();
    if let Some(dir) = report_dir {
        return run_cucumber_with_report_files(
            feature_root,
            dir,
            target_list,
            provenance_err,
            recorded_provenance,
        );
    }
    let writer = writer::Basic::stdout().summarized().normalized();
    Ok(run_cucumber_with_writer(
        feature_root,
        target_list,
        writer,
        provenance_err,
        recorded_provenance,
    ))
}

fn run_cucumber_with_report_files(
    feature_root: &Path,
    report_dir: &Path,
    targets: Vec<(PathBuf, String)>,
    provenance_err: &Arc<Mutex<Option<String>>>,
    recorded_provenance: &Arc<Mutex<Vec<RecordedInput>>>,
) -> Result<CucumberRunStats, String> {
    report::claim_report_dir(report_dir)?;
    let staging = tempfile::tempdir_in(report_dir)
        .map_err(|e| format!("create report staging dir in {}: {e}", report_dir.display()))?;
    let json_path = staging.path().join("cucumber.json");
    let junit_path = staging.path().join("junit.xml");
    let writer = writer::Basic::stdout()
        .summarized()
        .tee::<BddWorld, _>(writer::Json::for_tee(create_report_file(&json_path)?))
        .tee::<BddWorld, _>(writer::JUnit::for_tee(create_report_file(&junit_path)?, 1))
        .normalized();
    let stats = run_cucumber_with_writer(
        feature_root,
        targets,
        writer,
        provenance_err,
        recorded_provenance,
    );
    report::merge_cucumber_json_file(report_dir, &json_path)?;
    report::merge_junit_xml_file(report_dir, &junit_path)?;
    Ok(stats)
}

fn run_cucumber_with_writer<W>(
    feature_root: &Path,
    targets: Vec<(PathBuf, String)>,
    writer: W,
    provenance_err: &Arc<Mutex<Option<String>>>,
    recorded_provenance: &Arc<Mutex<Vec<RecordedInput>>>,
) -> CucumberRunStats
where
    W: cucumber::Writer<BddWorld> + Stats<BddWorld> + writer::Normalized + 'static,
    W::Cli: Default,
{
    let err_slot = Arc::clone(provenance_err);
    let prov_slot = Arc::clone(recorded_provenance);
    let runner = BddWorld::cucumber()
        .max_concurrent_scenarios(1)
        .with_writer(writer)
        .with_default_cli()
        .fail_on_skipped()
        .after(move |feature, _, sc, _, world| {
            let meta = (
                feature
                    .path
                    .as_deref()
                    .and_then(Path::to_str)
                    .unwrap_or("")
                    .to_owned(),
                sc.name.clone(),
                !sc.examples.is_empty(),
                sc.position.line,
            );
            finalize_world_fut(world, Arc::clone(&err_slot), Arc::clone(&prov_slot), meta)
        });
    let result =
        futures::executor::block_on(runner.filter_run(feature_root, move |feature, _, sc| {
            target_matches(&targets, feature, sc)
        }));
    CucumberRunStats::from_writer(&result)
}

impl CucumberRunStats {
    fn from_writer(writer: &impl Stats<BddWorld>) -> Self {
        Self {
            passed_steps: writer.passed_steps(),
            failed_steps: writer.failed_steps(),
            skipped_steps: writer.skipped_steps(),
            parsing_errors: writer.parsing_errors(),
            execution_has_failed: writer.execution_has_failed(),
        }
    }
}

fn create_report_file(path: &Path) -> Result<File, String> {
    File::create(path).map_err(|e| format!("create report file {}: {e}", path.display()))
}

fn canonical_or_owned(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn target_matches(targets: &[(PathBuf, String)], feature: &Feature, sc: &Scenario) -> bool {
    if targets.is_empty() {
        return true;
    }
    let actual = feature.path.as_deref().map(canonical_or_owned);
    targets.iter().any(|(path, name)| {
        if path.as_os_str().is_empty() {
            return sc.name.to_ascii_lowercase().contains(name);
        }
        sc.name == *name && actual.as_ref().is_some_and(|p| p == path)
    })
}

fn finalize_world_fut(
    world: Option<&mut BddWorld>,
    provenance_err: Arc<Mutex<Option<String>>>,
    recorded_provenance: Arc<Mutex<Vec<RecordedInput>>>,
    meta: (String, String, bool, usize),
) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + '_>> {
    Box::pin(async move { finalize_world(world, &provenance_err, &recorded_provenance, &meta) })
}

fn maybe_write_area_reports(
    report_dir: Option<&Path>,
    summary: &BddRunReport,
    before: &CheckoutRevisionState,
    after: &CheckoutRevisionState,
    source_changed: bool,
) -> Result<(), String> {
    let Some(dir) = report_dir else {
        return Ok(());
    };
    write_bdd_run_report(dir, summary)?;
    write_source_revision(dir, before, after, source_changed)?;
    Ok(())
}

fn build_run_report(
    area: BddArea,
    feature_path: &Path,
    scenario_filter: Option<&str>,
    stats: &CucumberRunStats,
    binary_path: &Path,
    provenance_entries: Vec<RecordedInput>,
) -> BddRunReport {
    BddRunReport::new(BddRunReportInput {
        area,
        feature_path,
        scenario_filter,
        passed_steps: stats.passed_steps,
        failed_steps: stats.failed_steps,
        skipped_steps: stats.skipped_steps,
        parsing_errors: stats.parsing_errors,
        binary_path,
        provenance_entries,
    })
}

fn finalize_world(
    world: Option<&mut BddWorld>,
    provenance_err: &Mutex<Option<String>>,
    recorded_provenance: &Mutex<Vec<RecordedInput>>,
    meta: &(String, String, bool, usize),
) {
    let Some(w) = world else {
        return;
    };
    steps::shell::write_scenario_final_capture(w, &meta.0, &meta.1, meta.2, meta.3);
    if let Ok(mut entries) = recorded_provenance.lock() {
        entries.extend(w.provenance.entries().iter().cloned());
    }
    if let Err(err) = w.provenance.verify_acceptance()
        && let Ok(mut guard) = provenance_err.lock()
    {
        *guard = Some(err);
    }
    w.recycle_app();
}

fn take_recorded_provenance(slot: &Mutex<Vec<RecordedInput>>) -> Vec<RecordedInput> {
    slot.lock()
        .map(|mut guard| std::mem::take(&mut *guard))
        .unwrap_or_default()
}

fn take_provenance_error(slot: &Mutex<Option<String>>) -> Option<String> {
    slot.lock().ok().and_then(|mut guard| guard.take())
}

fn validate_cucumber_outcome(area: BddArea, stats: &CucumberRunStats) -> Result<(), String> {
    if stats.execution_has_failed || stats.passed_steps == 0 {
        return Err(format!(
            "BDD area {}: passed_steps={} failed_steps={} skipped_steps={} parsing_errors={}",
            area.as_str(),
            stats.passed_steps,
            stats.failed_steps,
            stats.skipped_steps,
            stats.parsing_errors
        ));
    }
    Ok(())
}
