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
pub mod a11y_bounds;
pub mod a11y_find;
pub mod a11y_macos;
pub mod areas;
#[cfg(target_os = "linux")]
pub mod atspi_reader;
pub mod binary_locator;
pub mod cucumber_runner;
pub mod digest_text;
pub mod display_guard;
pub mod driver;
pub mod driver_transport;
pub mod input;
pub mod input_actions;
pub mod input_platform;
pub mod input_platform_scripts;
#[cfg(target_os = "linux")]
mod input_release;
#[cfg(target_os = "linux")]
pub mod input_wayland;
#[cfg(target_os = "linux")]
pub mod input_windows;
pub mod machine_slots;
pub mod made_fixtures;
pub mod missing_fixtures;
#[cfg(target_os = "linux")]
pub mod nested_weston;
pub mod process_pool;
pub mod report;
pub mod run_folder;
pub mod scenario_queue;
pub mod scroll_into_view;
pub mod second_display;
pub mod sketch_points;
pub mod snapshot;
pub mod step_bindings;
pub mod step_index;
pub mod steps;
pub mod wait;
pub mod window_size;
pub mod window_state;
pub mod world;
pub mod world_state;
pub mod world_widgets;

#[cfg(test)]
mod a11y_tests;
#[cfg(test)]
mod binary_locator_tests;
#[cfg(test)]
mod display_guard_tests;
#[cfg(test)]
mod fixture_tests;
#[cfg(test)]
mod machine_slots_tests;
#[cfg(all(test, target_os = "linux"))]
mod nested_weston_tests;
#[cfg(test)]
mod report_tests;
#[cfg(test)]
mod run_folder_tests;
#[cfg(test)]
mod scenario_queue_tests;
#[cfg(test)]
mod unit_tests;
#[cfg(test)]
mod unit_tests_ext;

pub use a11y::{
    A11yNode, collect_accessible_text, find_widget_by_name, parse_a11y_tree_json,
    query_accessible_widgets, query_atspi_widgets,
};
pub use areas::{BddArea, StepBindingDiagnostic, discover_features, resolve_feature_path};
pub use driver::{AppProcess, LaunchMode, WireCaller, resolve_oblikovati_binary};
pub use input::{
    InputChannelProvenance, InputProvenanceLedger, NativeOsInput, OsWindowInfo, RecordedInput,
};
pub use input_actions::{
    HeldDrag, KEYSYM_ALT_L, KEYSYM_BACKSPACE, KEYSYM_CONTROL_L, KEYSYM_DELETE, KEYSYM_ESCAPE,
    KEYSYM_RETURN, KEYSYM_SHIFT_L, KEYSYM_SUPER_L, KEYSYM_TAB, ascii_to_keysym,
    interpolate_drag_points, named_key_keysym,
};
pub use input_platform::{
    PointerAction, dispatch_drag, dispatch_key_combo, dispatch_pointer_action, dispatch_scroll,
    dispatch_type_text,
};
pub use missing_fixtures::{MissingFixture, missing_fixtures};
pub use report::{
    BddRunReport, BddRunReportInput, CheckoutRevisionState, inspect_checkout_revision,
    read_pinned_snapshot_commit, write_bdd_run_report, write_source_revision,
};
pub use scenario_queue::run_queued_scenarios;
pub use sketch_points::mm_point;
pub use snapshot::{is_strict_pinned, resolve_verified_root};
pub use step_bindings::{StepBindingSummary, evaluate_step_bindings};
pub use wait::{PumpOutcome, PumpTimeoutError, pump_until};
pub use world::{
    AssemblyBddState, BddWorld, DrawingBddState, PartBddState, ShellBddState, SketchBddState,
};

use cucumber_runner::{ScenarioChoice, run_cucumber_scenarios, validate_cucumber_outcome};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Run all pinned `MCAD-Scenarios` for `area`, enforcing `OBK_BDD_REQUIRE_PINNED=1`.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd_core::{BddArea, run_area_scenarios};
/// run_area_scenarios(BddArea::Sketch).unwrap();
/// ```
pub fn run_area_scenarios(area: BddArea) -> Result<(), String> {
    let feature_filter = std::env::var("OBK_BDD_FEATURE").ok();
    run_area_scenarios_for(area, feature_filter.as_deref(), None)
}

fn explicit_feature_mismatch(feature_rel: &str) -> bool {
    std::env::var("OBK_BDD_FEATURE").is_ok_and(|filter| !areas::selects(&filter, feature_rel))
}

/// Run all scenarios in one pinned `feature_rel` file under `area` against the live `oblikovati` binary.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd_core::{BddArea, run_area_feature_scenarios};
/// run_area_feature_scenarios(BddArea::Drawing, "sheets/sheets.feature").unwrap();
/// ```
pub fn run_area_feature_scenarios(area: BddArea, feature_rel: &str) -> Result<(), String> {
    if explicit_feature_mismatch(feature_rel) {
        return Ok(());
    }
    run_area_scenarios_for(area, Some(feature_rel), None)
}

/// Run one deterministic `shard_index` of `shard_total` (`0..shard_total`) scenarios in `feature_rel`.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd_core::{BddArea, run_area_feature_scenarios_shard};
/// run_area_feature_scenarios_shard(BddArea::Assembly, "assembly-constraint-dialog/assembly-constraint-dialog.feature", 0, 3).unwrap();
/// ```
pub fn run_area_feature_scenarios_shard(
    area: BddArea,
    feature_rel: &str,
    shard_index: usize,
    shard_total: usize,
) -> Result<(), String> {
    if explicit_feature_mismatch(feature_rel) {
        return Ok(());
    }
    run_shard(area, Some(feature_rel), (shard_index, shard_total))
}

/// Run one part of all scenarios of `area`, because one test has a time limit.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd_core::{BddArea, run_area_scenarios_shard};
/// run_area_scenarios_shard(BddArea::AdvancedSurfacing, 0, 32).unwrap();
/// ```
pub fn run_area_scenarios_shard(
    area: BddArea,
    shard_index: usize,
    shard_total: usize,
) -> Result<(), String> {
    let filtered = std::env::var("OBK_BDD_FEATURE").is_ok_and(|filter| !filter.trim().is_empty());
    match (filtered, shard_index) {
        // A feature can have fewer scenarios than there are parts: the first part runs all of them.
        (true, 0) => run_area_scenarios(area),
        (true, _) => Ok(()),
        (false, _) => run_shard(area, None, (shard_index, shard_total)),
    }
}

fn run_shard(
    area: BddArea,
    feature_filter: Option<&str>,
    (shard_index, shard_total): (usize, usize),
) -> Result<(), String> {
    if shard_total == 0 || shard_index >= shard_total {
        return Err(format!(
            "invalid BDD shard {shard_index}/{shard_total}: expected 0 <= index < total"
        ));
    }
    let has_filter = std::env::var("OBK_BDD_SCENARIO")
        .ok()
        .is_some_and(|s| !s.trim().is_empty());
    if has_filter && shard_index > 0 {
        return Ok(());
    }
    run_area_scenarios_for(
        area,
        feature_filter,
        (!has_filter).then_some((shard_index, shard_total)),
    )
}

fn run_area_scenarios_for(
    area: BddArea,
    feature_filter: Option<&str>,
    shard: Option<(usize, usize)>,
) -> Result<(), String> {
    let checkout_root = snapshot::resolve_verified_root()?;
    let before = inspect_checkout_revision(&checkout_root);
    let choice = ScenarioChoice {
        text: std::env::var("OBK_BDD_SCENARIO").ok(),
        shard,
        line: None,
    };
    let report_dir = std::env::var_os("OBK_BDD_REPORTS").map(PathBuf::from);
    let area_dir = resolve_feature_path(&checkout_root, area, feature_filter);
    require_known_feature(&checkout_root, area, feature_filter, &area_dir)?;
    let missing = report_missing_fixtures(area, &checkout_root, &area_dir)?;
    let bin = resolve_oblikovati_binary().unwrap_or_default();
    let run = execute_area_run(area, &area_dir, &choice, report_dir.as_deref(), &bin)?;
    let after = inspect_checkout_revision(&checkout_root);
    finalize_area_reports(report_dir.as_deref(), &run.report, &before, &after)?;
    run.error.map_or(Ok(()), |error| match missing {
        Some(missing) => Err(format!("{error}\n{missing}")),
        None => Err(error),
    })
}

/// A wrong feature name must not start the complete area, which takes hours.
fn require_known_feature(
    root: &Path,
    area: BddArea,
    filter: Option<&str>,
    found: &Path,
) -> Result<(), String> {
    let filter = filter.map_or("", str::trim);
    if filter.is_empty() || found != resolve_feature_path(root, area, None) {
        return Ok(());
    }
    Err(format!(
        "BDD area {}: feature {filter:?}: expected the folder or the path of a feature",
        area.as_str()
    ))
}

/// Name all missing fixtures together before the first window opens, and not one for each scenario.
fn report_missing_fixtures(
    area: BddArea,
    root: &Path,
    area_dir: &Path,
) -> Result<Option<String>, String> {
    let features = features_present(area, area_dir)?;
    let missing = missing_fixtures(root, &features)?;
    let message = (!missing.is_empty()).then(|| missing_fixtures::describe(&missing));
    if let Some(message) = &message {
        eprintln!("{message}");
    }
    Ok(message)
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
/// use oblikovati_bdd_core::{BddArea, run_area_step_diagnostic};
/// let _diag = run_area_step_diagnostic(BddArea::Sketch).unwrap();
/// ```
pub fn run_area_step_diagnostic(area: BddArea) -> Result<StepBindingDiagnostic, String> {
    let checkout_root = snapshot::resolve_verified_root()?;
    let feature_filter = std::env::var("OBK_BDD_FEATURE").ok();
    let report_dir = std::env::var_os("OBK_BDD_REPORTS").map(PathBuf::from);
    let source = resolve_feature_path(&checkout_root, area, feature_filter.as_deref());
    areas::write_step_binding_diagnostic(area, &checkout_root, &source, report_dir.as_deref())
}

fn features_present(area: BddArea, dir: &Path) -> Result<Vec<PathBuf>, String> {
    let features = discover_features(dir)?;
    if features.is_empty() {
        return Err(format!(
            "BDD area {}: no .feature files found under {}",
            area.as_str(),
            dir.display()
        ));
    }
    Ok(features)
}

struct AreaRunResult {
    report: BddRunReport,
    error: Option<String>,
}

fn execute_area_run(
    area: BddArea,
    area_dir: &Path,
    choice: &ScenarioChoice,
    report_dir: Option<&Path>,
    binary_path: &Path,
) -> Result<AreaRunResult, String> {
    let provenance_err = Arc::new(Mutex::new(None));
    let recorded_provenance = Arc::new(Mutex::new(Vec::new()));
    let stats = run_cucumber_scenarios(
        area_dir,
        choice,
        report_dir,
        &provenance_err,
        &recorded_provenance,
    )?;
    let entries = recorded_provenance
        .lock()
        .map(|mut g| std::mem::take(&mut *g))
        .unwrap_or_default();
    let report = BddRunReport::new(BddRunReportInput {
        area,
        feature_path: area_dir,
        scenario_filter: choice.text.as_deref(),
        passed_steps: stats.passed_steps,
        failed_steps: stats.failed_steps,
        skipped_steps: stats.skipped_steps,
        parsing_errors: stats.parsing_errors,
        binary_path,
        provenance_entries: entries,
    });
    let error = provenance_err
        .lock()
        .ok()
        .and_then(|mut g| g.take())
        .or_else(|| validate_cucumber_outcome(area, &stats).err());
    Ok(AreaRunResult { report, error })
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
