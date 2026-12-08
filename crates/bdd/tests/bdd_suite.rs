// SPDX-License-Identifier: GPL-2.0-only
//! Dedicated black-box Tier-3 BDD test entry points invoked by `cargo test -p oblikovati-bdd`
//! and `cargo xtask bdd {steps,run}` across all six areas against the pinned `MCAD-Scenarios`.

#![allow(unused_crate_dependencies)]

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use oblikovati_bdd::run_area_scenarios;
use oblikovati_bdd::{BddArea, run_area_step_diagnostic};

fn configured_area(default: BddArea) -> BddArea {
    match std::env::var("OBK_BDD_AREA") {
        Ok(raw) if !raw.trim().is_empty() => BddArea::parse(&raw).expect("valid OBK_BDD_AREA"),
        _ => default,
    }
}

#[test]
fn application_step_bindings_cover_selected_source() {
    let area = configured_area(BddArea::Application);
    let report = run_area_step_diagnostic(area).expect("step diagnostic should succeed");
    assert!(
        report.scenario_count >= 1,
        "area {} must contain at least 1 pinned scenario",
        area.as_str()
    );
}

#[test]
fn sketch_step_binding_diagnostic() {
    let report = run_area_step_diagnostic(BddArea::Sketch).expect("sketch step diagnostic");
    assert!(report.scenario_count >= 1);
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn application_scenarios_use_the_native_window() {
    let area = configured_area(BddArea::Application);
    run_area_scenarios(area).expect("application/selected area black-box BDD scenarios");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn sketch_scenarios_use_the_native_window() {
    run_area_scenarios(BddArea::Sketch).expect("sketch black-box BDD scenarios");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn solid_model_scenarios_use_the_native_window() {
    run_area_scenarios(BddArea::SolidModel).expect("solid-model black-box BDD scenarios");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn assembly_scenarios_use_the_native_window() {
    run_area_scenarios(BddArea::Assembly).expect("assembly black-box BDD scenarios");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn drawing_scenarios_use_the_native_window() {
    run_area_scenarios(BddArea::Drawing).expect("drawing black-box BDD scenarios");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn sketch3d_scenarios_use_the_native_window() {
    run_area_scenarios(BddArea::Sketch3d).expect("sketch3d black-box BDD scenarios");
}
