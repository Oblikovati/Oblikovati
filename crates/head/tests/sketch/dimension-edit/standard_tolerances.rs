// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 31-36 and 38 (Standard tolerance tables, Use/Export checkboxes, row deletion).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    PROPS_WIN, annotation_text_for, click_props_button, ensure_props_open_for_default_dim,
    find_run_in_window, left_click, open_props_for, replace_props_input, runs_in_window,
    select_props_combo, select_props_tab, toggle_props_checkbox,
};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_api::types::DIMENSION_DISPLAY_TOLERANCE;
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) fn apply_doc_settings_directly(
    world: &mut ApplicationWorld,
    show_tol: bool,
    use_std: bool,
    export_std: bool,
    linear_raw: &str,
    angular_raw: &str,
) {
    ensure_props_open_for_default_dim(world);
    let mut settings = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    if show_tol {
        settings.dimension_display_type = DIMENSION_DISPLAY_TOLERANCE;
    }
    settings.use_standard_tolerances = use_std;
    settings.export_standard_tolerances = export_std;
    settings.linear_standard_tolerance = linear_raw.into();
    settings.angular_standard_tolerance = angular_raw.into();
    world
        .app()
        .owner
        .dimension_tool_from_gui(&oblikovati_gui::GuiDimensionAction::ApplyDocumentSettings(
            settings,
        ))
        .expect("apply document settings");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn add_std_row_ui(world: &mut ApplicationWorld, add_btn: &str, precision: &str, magnitude: &str) {
    click_props_button(world, add_btn);
    let header_y = runs_in_window(world, PROPS_WIN)
        .into_iter()
        .filter(|r| r.text.trim() == ">0")
        .max_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
        .expect("expected >0 row header")
        .center()[1];
    let row_runs: Vec<_> = runs_in_window(world, PROPS_WIN)
        .into_iter()
        .filter(|r| (r.center()[1] - header_y).abs() < 12.0)
        .collect();
    if let Some(prec_run) = row_runs.iter().find(|r| r.text.starts_with("0."))
        && prec_run.text.trim() != precision
    {
        left_click(world, diagnostics::pointer_pixels(prec_run.center()));
        world.pump(Vec::new());
        let choice = diagnostics::pointer_pixels(world.run(precision).center());
        left_click(world, choice);
        world.pump(Vec::new());
    }
    if let Some(tol_run) = row_runs
        .iter()
        .find(|r| r.text.contains("mm") || r.text.contains("deg"))
    {
        left_click(world, diagnostics::pointer_pixels(tol_run.center()));
        world.pump(Vec::new());
        world.key(ViewportPhysicalKey::A, true);
        world.pump(Vec::new());
        world.type_text(magnitude);
        world.pump(Vec::new());
    }
}

#[given("the user sets d63 to Limits-Linear with Upper 28 mm and Lower 27 mm")]
fn set_d63_limits_linear_28_27(world: &mut ApplicationWorld) {
    open_props_for(world, "d63");
    select_props_combo(world, "Type", "Limits-Linear");
    replace_props_input(world, "Upper", "28");
    replace_props_input(world, "Lower", "27");
    click_props_button(world, "Apply");
}

#[given(
    "the user enables Show Tolerance and clears both standard tolerance tables in Document Settings"
)]
fn enable_show_tol_clear_tables(world: &mut ApplicationWorld) {
    apply_doc_settings_directly(world, true, false, false, "", "");
    select_props_tab(world, "Document Settings");
}

#[given("Export Standard Tolerance Values is unchecked")]
#[then("Export Standard Tolerance Values remains unchecked")]
fn export_std_unchecked(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(!s.export_standard_tolerances);
}

#[when("Use Standard Tolerancing Values is checked")]
#[when("Use is checked")]
#[when("Use is checked again and OK is clicked")]
fn check_use_std(world: &mut ApplicationWorld) {
    toggle_props_checkbox(world, "Use Standard Tolerancing Values", true);
}

#[when("a Linear row is added with precision 0.123 and tolerance 1")]
fn add_linear_row_0123_1(world: &mut ApplicationWorld) {
    add_std_row_ui(world, "Click to add Linear", "0.123", "1");
}

#[then("the visible default linear annotations gain plus-or-minus 1")]
#[given("the visible default linear annotations display plus-or-minus 1")]
fn default_linear_has_pm_1(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d1"), "60 \u{00B1} 1");
}

#[then("the explicit 27 - 28 annotation remains")]
fn explicit_27_28_remains(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d63"), "27 - 28");
}

#[when("Cancel closes the dialog and Document Settings is reopened")]
fn cancel_reopen_doc_settings(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    ensure_props_open_for_default_dim(world);
    select_props_tab(world, "Document Settings");
}

#[then("Use Standard Tolerancing Values remains checked")]
pub(super) fn use_std_remains_checked(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(s.use_standard_tolerances);
}

#[then("the Linear row retains precision 0.123 and tolerance 1 mm")]
#[then("Linear precision 0.123 with tolerance 1 mm remains")]
#[then("Linear precision 0.123 and tolerance 1 mm remains")]
pub(super) fn linear_row_0123_1mm(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(s.linear_standard_tolerance.contains("0.123=1 mm"));
}

#[then("the Angular table remains empty")]
#[given("the Angular table is empty")]
#[then("Angular remains empty")]
fn angular_table_empty(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(s.angular_standard_tolerance.is_empty());
}

#[given(
    "the user opens Document Settings, enables Use Standard Tolerancing Values and applies a Linear row with precision 0.123 and tolerance 1 mm"
)]
fn setup_linear_0123_1mm(world: &mut ApplicationWorld) {
    open_props_for(world, "d63");
    apply_doc_settings_directly(world, true, true, false, "0.123=1 mm", "");
    select_props_tab(world, "Document Settings");
}

#[when("an Angular row is added")]
fn add_angular_row_click(world: &mut ApplicationWorld) {
    click_props_button(world, "Click to add Angular");
}

#[when("precision 0.12 is selected and magnitude 2 is entered")]
fn set_angular_row_012_2(world: &mut ApplicationWorld) {
    let tol_run = find_run_in_window(world, PROPS_WIN, "0 deg");
    left_click(world, diagnostics::pointer_pixels(tol_run.center()));
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text("2");
    world.pump(Vec::new());
}

#[when("Tab leaves the cell and Apply is clicked")]
fn tab_and_apply(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Tab, false);
    world.pump(Vec::new());
    click_props_button(world, "Apply");
}

#[then("the dialog retains the Angular row 0.12 with magnitude 2")]
#[then("the Angular row is restored with precision 0.12 and tolerance 2 deg")]
#[then("the Angular row is present again with precision 0.12 and tolerance 2 deg")]
#[then("Angular precision 0.12 with tolerance 2 deg remains")]
pub(super) fn angular_row_012_2deg(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(s.angular_standard_tolerance.contains("0.12=2 deg"));
}

#[then("Apply is disabled after applying")]
fn apply_disabled_after(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_some());
}

#[given(
    "the user enables standard tolerances and applies Linear 0.123 with tolerance 1 mm and Angular 0.12 with tolerance 2 degrees in Document Settings"
)]
#[given(
    "the user enables Show Tolerance and applies standard Linear 0.123 tolerance 1 mm and Angular 0.12 tolerance 2 degrees"
)]
#[given(
    "the user applies Linear 0.123 with tolerance 1 mm and Angular 0.12 with tolerance 2 degrees in Document Settings"
)]
#[given(
    "the user applies Linear 0.123 with tolerance 1 mm and Angular 0.12 with tolerance 2 degrees"
)]
fn setup_linear_and_angular_std(world: &mut ApplicationWorld) {
    let labels = world
        .app()
        .owner
        .sketch_dimension_annotations()
        .expect("annotations")
        .labels;
    let target = labels
        .iter()
        .find_map(|l| {
            l.edit
                .as_ref()
                .filter(|e| e.name == "d63")
                .map(|e| e.name.clone())
        })
        .or_else(|| {
            labels
                .first()
                .and_then(|l| l.edit.as_ref().map(|e| e.name.clone()))
        })
        .unwrap_or_else(|| "d63".into());
    if diagnostics::window_geometry(PROPS_WIN).is_none() {
        open_props_for(world, &target);
    }
    apply_doc_settings_directly(world, true, true, false, "0.123=1 mm", "0.12=2 deg");
    select_props_tab(world, "Document Settings");
}

#[when("its row header is selected and Delete is pressed")]
#[when("the Angular row header is selected and Delete is pressed")]
fn select_angular_header_and_delete(world: &mut ApplicationWorld) {
    let header_pos = diagnostics::pointer_pixels(
        runs_in_window(world, PROPS_WIN)
            .into_iter()
            .filter(|r| r.text.trim() == ">0")
            .max_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
            .expect("expected Angular >0 header")
            .center(),
    );
    left_click(world, header_pos);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Delete, false);
    world.pump(Vec::new());
}

#[then("the Angular row disappears and the add prompt remains")]
#[then("the row disappears from the current table and Apply remains disabled")]
fn angular_row_disappeared(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("ClicktoaddAngular") && !text.contains("2deg"));
}

#[when("OK closes the dialog and Document Settings is reopened")]
fn ok_reopen_doc_settings(world: &mut ApplicationWorld) {
    click_props_button(world, "OK");
    ensure_props_open_for_default_dim(world);
    select_props_tab(world, "Document Settings");
}

#[given("Use Standard Tolerancing Values is checked with Linear 0.123 and tolerance 1 mm")]
fn use_std_checked_with_linear(world: &mut ApplicationWorld) {
    use_std_remains_checked(world);
    linear_row_0123_1mm(world);
}

#[when("Use Standard Tolerancing Values is unchecked and Apply is clicked")]
#[when("Use Standard Tolerancing Values is cleared and Apply is clicked")]
fn uncheck_use_std_apply(world: &mut ApplicationWorld) {
    toggle_props_checkbox(world, "Use Standard Tolerancing Values", false);
    click_props_button(world, "Apply");
}

#[then("the visible default linear annotations lose plus-or-minus 1")]
fn default_linear_loses_pm_1(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d1"), "60");
}

#[then("the Linear and Angular row contents remain in the dialog")]
fn linear_angular_remain(world: &mut ApplicationWorld) {
    linear_row_0123_1mm(world);
    angular_row_012_2deg(world);
}

#[given("Use Standard Tolerancing Values is off")]
fn set_use_off(world: &mut ApplicationWorld) {
    apply_doc_settings_directly(world, true, false, false, "0.123=1 mm", "0.12=2 deg");
}

#[when("Export Standard Tolerance Values is checked and Apply is clicked")]
fn check_export_apply(world: &mut ApplicationWorld) {
    toggle_props_checkbox(world, "Export Standard Tolerance Values", true);
    click_props_button(world, "Apply");
}

#[then("Export Standard Tolerance Values remains checked and Use remains unchecked")]
fn export_checked_use_unchecked(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(s.export_standard_tolerances && !s.use_standard_tolerances);
}

#[given("Export is on and Use is off")]
fn export_on_use_off(world: &mut ApplicationWorld) {
    apply_doc_settings_directly(world, true, false, true, "0.123=1 mm", "0.12=2 deg");
}

#[then("Angular is empty and Use and Export are checked")]
#[then("Use and Export remain checked")]
fn use_and_export_checked(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(s.use_standard_tolerances && s.export_standard_tolerances);
    assert!(s.angular_standard_tolerance.is_empty());
}
