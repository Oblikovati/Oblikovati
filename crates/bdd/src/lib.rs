// SPDX-License-Identifier: GPL-2.0-only
//! Dedicated black-box Tier-3 BDD runner for Oblikovati (`oblikovati-bdd`).
//!
//! Strictly depends ONLY on `oblikovati-api` (zero white-box workspace or kernel dependencies).
//! Restores and verifies the pinned `MCAD-Scenarios` snapshot via `tools/bdd/verify_snapshot.py`,
//! spawns the real live native `oblikovati` window (`--automation-listen`), drives it through
//! real native OS input (`XTest` / X11 window properties / AT-SPI) and typed
//! [`oblikovati_api::client::Client`] calls, waits via bounded [`pump_until`], and captures real
//! Vulkan framebuffers.
#![cfg_attr(test, allow(unused_crate_dependencies))]

pub mod a11y;
pub mod areas;
mod binary_locator;
pub mod driver;
mod driver_transport;
pub mod input;
pub mod input_actions;
mod process_pool;
pub mod report;
pub mod snapshot;
pub mod step_bindings;
pub mod steps;
pub mod wait;
pub mod world;

#[cfg(test)]
mod unit_tests;

pub use a11y::{
    A11yNode, collect_accessible_text, find_widget_by_name, parse_a11y_tree_json,
    query_atspi_widgets,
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
pub use report::{BddRunReport, BddRunReportInput, write_bdd_run_report};
pub use snapshot::{is_strict_pinned, resolve_verified_root};
pub use step_bindings::{StepBindingSummary, evaluate_step_bindings, evaluate_step_bindings_with};
pub use wait::{PumpOutcome, PumpTimeoutError, pump_until};
pub use world::{
    AssemblyBddState, BddWorld, DrawingBddState, PartBddState, ShellBddState, SketchBddState,
};

use cucumber::{World as _, WriterExt as _, gherkin::Scenario, writer, writer::Stats};
use std::{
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
    let checkout_root = snapshot::resolve_verified_root()?;
    let feature_filter = std::env::var("OBK_BDD_FEATURE").ok();
    let scenario_filter = std::env::var("OBK_BDD_SCENARIO").ok();
    let area_dir = resolve_feature_path(&checkout_root, area, feature_filter.as_deref());
    ensure_features_present(area, &area_dir)?;
    let targets = selected_ported_targets(&area_dir, area, scenario_filter.as_deref())?;
    for (feature_path, expected_scenario) in targets {
        run_single_pinned_feature(area, &feature_path, expected_scenario.as_deref())?;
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
) -> Result<Vec<(PathBuf, Option<String>)>, String> {
    let needle = scenario_filter
        .filter(|s| !s.trim().is_empty())
        .map(str::to_ascii_lowercase);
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
) -> Result<Option<(PathBuf, Option<String>)>, String> {
    if needle.is_some_and(|n| !entry.scenario_name.to_ascii_lowercase().contains(n)) {
        return Ok(None);
    }
    let path = area_dir.join(entry.feature_rel);
    if !path.is_file() {
        return Err(format!(
            "pinned feature missing for {}: {}",
            area.as_str(),
            path.display()
        ));
    }
    Ok(Some((path, Some(entry.scenario_name.to_owned()))))
}

fn run_single_pinned_feature(
    area: BddArea,
    feature_path: &Path,
    expected_scenario: Option<&str>,
) -> Result<(), String> {
    let provenance_err = Arc::new(Mutex::new(None));
    let writer = execute_cucumber_feature(feature_path, expected_scenario, &provenance_err);
    maybe_write_run_report(area, feature_path, expected_scenario, &writer)?;
    if let Ok(mut guard) = provenance_err.lock()
        && let Some(err) = guard.take()
    {
        return Err(err);
    }
    validate_cucumber_outcome(area, &writer)
}

fn execute_cucumber_feature(
    feature_path: &Path,
    expected_scenario: Option<&str>,
    provenance_err: &Arc<Mutex<Option<String>>>,
) -> impl Stats<BddWorld> {
    let expected = expected_scenario.map(str::to_owned);
    let err_slot = Arc::clone(provenance_err);
    let runner = BddWorld::cucumber()
        .max_concurrent_scenarios(1)
        .with_writer(writer::Basic::stdout().summarized().normalized())
        .with_default_cli()
        .fail_on_skipped()
        .after(move |_, _, _, _, world| finalize_world_fut(world, Arc::clone(&err_slot)));
    futures::executor::block_on(runner.filter_run(feature_path, move |_, _, sc| {
        scenario_matches(sc, expected.as_deref())
    }))
}

fn finalize_world_fut(
    world: Option<&mut BddWorld>,
    provenance_err: Arc<Mutex<Option<String>>>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + '_>> {
    Box::pin(async move { finalize_world(world, &provenance_err) })
}

fn maybe_write_run_report(
    area: BddArea,
    feature_path: &Path,
    expected_scenario: Option<&str>,
    writer: &impl Stats<BddWorld>,
) -> Result<(), String> {
    let Some(report_dir) = std::env::var_os("OBK_BDD_REPORTS").map(PathBuf::from) else {
        return Ok(());
    };
    let bin = resolve_oblikovati_binary().unwrap_or_default();
    let summary = build_run_report(area, feature_path, expected_scenario, writer, &bin);
    write_bdd_run_report(&report_dir, &summary).map(|_| ())
}

fn build_run_report(
    area: BddArea,
    feature_path: &Path,
    scenario_filter: Option<&str>,
    writer: &impl Stats<BddWorld>,
    binary_path: &Path,
) -> BddRunReport {
    BddRunReport::new(BddRunReportInput {
        area,
        feature_path,
        scenario_filter,
        passed_steps: writer.passed_steps(),
        failed_steps: writer.failed_steps(),
        skipped_steps: writer.skipped_steps(),
        parsing_errors: writer.parsing_errors(),
        binary_path,
        provenance_entries: Vec::new(),
    })
}

fn finalize_world(world: Option<&mut BddWorld>, provenance_err: &Mutex<Option<String>>) {
    let Some(w) = world else {
        return;
    };
    if let Err(err) = w.provenance.verify_acceptance()
        && let Ok(mut guard) = provenance_err.lock()
    {
        *guard = Some(err);
    }
    w.recycle_app();
}

fn scenario_matches(sc: &Scenario, expected: Option<&str>) -> bool {
    match expected {
        Some(name) => sc.name == name,
        None => true,
    }
}

fn validate_cucumber_outcome(area: BddArea, writer: &impl Stats<BddWorld>) -> Result<(), String> {
    if writer.execution_has_failed() || writer.passed_steps() == 0 {
        return Err(format!(
            "BDD area {}: passed_steps={} failed_steps={} skipped_steps={} parsing_errors={}",
            area.as_str(),
            writer.passed_steps(),
            writer.failed_steps(),
            writer.skipped_steps(),
            writer.parsing_errors()
        ));
    }
    Ok(())
}
