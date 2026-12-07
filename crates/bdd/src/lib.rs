// SPDX-License-Identifier: GPL-2.0-only
//! Dedicated black-box Tier-3 BDD runner for Oblikovati (`oblikovati-bdd`).
//!
//! Strictly depends ONLY on `oblikovati-api` (zero white-box workspace or kernel dependencies).
//! Spawns the real `oblikovati` executable, drives it through native OS input or the public
//! `oblikovati-api` wire boundary, waits via bounded [`pump_until`], and asserts against typed
//! [`oblikovati_api::client::Client`] responses.

pub mod areas;
pub mod driver;
pub mod input;
pub mod steps;
pub mod wait;
pub mod world;

#[cfg(test)]
mod unit_tests;

pub use areas::{BddArea, StepBindingDiagnostic, discover_features, resolve_feature_path};
pub use driver::{AppProcess, LaunchMode, RuntimeStatus, WireCaller, resolve_oblikovati_binary};
pub use input::{InputChannelProvenance, InputProvenanceLedger, NativeOsInput, RecordedInput};
pub use wait::{PumpOutcome, PumpTimeoutError, pump_until};
pub use world::{
    AssemblyBddState, BddWorld, DrawingBddState, PartBddState, ShellBddState, SketchBddState,
};

use cucumber::{World as _, WriterExt as _, writer, writer::Stats};
use std::path::PathBuf;

/// Run all Cucumber scenarios for `area`, honoring `OBK_BDD_ROOT`, `OBK_BDD_FEATURE`, and
/// `OBK_BDD_SCENARIO`, and failing on any failed or skipped step.
pub fn run_area_scenarios(area: BddArea) -> Result<(), String> {
    let root_override = std::env::var_os("OBK_BDD_ROOT").map(PathBuf::from);
    let feature_filter = std::env::var("OBK_BDD_FEATURE").ok();
    let scenario_filter = std::env::var("OBK_BDD_SCENARIO").ok();
    let source = resolve_feature_path(area, root_override.as_deref(), feature_filter.as_deref());
    let features = discover_features(&source)?;
    if features.is_empty() {
        return Err(format!(
            "BDD area {}: no .feature files found under {}",
            area.as_str(),
            source.display()
        ));
    }

    let writer = futures::executor::block_on(async move {
        let runner = BddWorld::cucumber()
            .max_concurrent_scenarios(1)
            .with_writer(writer::Basic::stdout().summarized().normalized())
            .with_default_cli()
            .fail_on_skipped();
        if let Some(filter) = scenario_filter.filter(|s| !s.trim().is_empty()) {
            let needle = filter.to_ascii_lowercase();
            runner
                .filter_run(&source, move |_, _, sc| {
                    sc.name.to_ascii_lowercase().contains(&needle)
                })
                .await
        } else {
            runner.run(&source).await
        }
    });

    if writer.execution_has_failed() {
        return Err(format!(
            "BDD area {}: failed_steps={} skipped_steps={} parsing_errors={}",
            area.as_str(),
            writer.failed_steps(),
            writer.skipped_steps(),
            writer.parsing_errors()
        ));
    }
    Ok(())
}

/// Run the fast step-binding diagnostic for `area`, writing `step-bindings.json` to `OBK_BDD_REPORTS`.
pub fn run_area_step_diagnostic(area: BddArea) -> Result<StepBindingDiagnostic, String> {
    let root_override = std::env::var_os("OBK_BDD_ROOT").map(PathBuf::from);
    let feature_filter = std::env::var("OBK_BDD_FEATURE").ok();
    let report_dir = std::env::var_os("OBK_BDD_REPORTS").map(PathBuf::from);
    let source = resolve_feature_path(area, root_override.as_deref(), feature_filter.as_deref());
    areas::write_step_binding_diagnostic(area, &source, report_dir.as_deref())
}
