// SPDX-License-Identifier: GPL-2.0-only
//! Dedicated black-box Tier-3 BDD test entry points invoked by `cargo test -p oblikovati-bdd`
//! and `cargo xtask bdd {steps,run}` across all six areas against the pinned `MCAD-Scenarios`.

#![allow(unused_crate_dependencies)]

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use oblikovati_bdd::{run_area_feature_scenarios, run_area_scenarios};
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
macro_rules! drawing_feature_test {
    ($fn_name:ident, $feature:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios(BddArea::Drawing, $feature)
                .expect(concat!("drawing black-box BDD: ", $feature));
        }
    };
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod drawing_features {
    use super::*;
    drawing_feature_test!(drawing_scenarios_sheets, "sheets/sheets.feature");
    drawing_feature_test!(drawing_scenarios_base_view, "base-view/base-view.feature");
    drawing_feature_test!(
        drawing_scenarios_projected_view,
        "projected-view/projected-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_auxiliary_view,
        "auxiliary-view/auxiliary-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_section_view,
        "section-view/section-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_detail_view,
        "detail-view/detail-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_break_view,
        "break-view/break-view.feature"
    );
    drawing_feature_test!(drawing_scenarios_break_out, "break-out/break-out.feature");
    drawing_feature_test!(drawing_scenarios_crop_view, "crop-view/crop-view.feature");
    drawing_feature_test!(
        drawing_scenarios_slice_view,
        "slice-view/slice-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_overlay_view,
        "overlay-view/overlay-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_view_shared,
        "drawing-view-shared/drawing-view-shared.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_general_dimension,
        "general-dimension/general-dimension.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_baseline_dimension,
        "baseline-dimension/baseline-dimension.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_baseline_dimension_set,
        "baseline-dimension-set/baseline-dimension-set.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_ordinate_dimension,
        "ordinate-dimension/ordinate-dimension.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_ordinate_dimension_set,
        "ordinate-dimension-set/ordinate-dimension-set.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_general_table,
        "general-table/general-table.feature"
    );
    drawing_feature_test!(drawing_scenarios_text_note, "text-note/text-note.feature");
    drawing_feature_test!(
        drawing_scenarios_leader_text,
        "leader-text/leader-text.feature"
    );
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn sketch3d_scenarios_use_the_native_window() {
    run_area_scenarios(BddArea::Sketch3d).expect("sketch3d black-box BDD scenarios");
}
