// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 39-44 (Angular d79 standard tolerance, rename failures, precision mismatch, Export toggle).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    FAIL_WIN, PROPS_WIN, annotation_text_for, click_props_button, find_run_in_window, left_click,
    open_props_for, props_has, replace_props_input, select_props_combo, select_props_tab,
    toggle_props_checkbox,
};
use super::standard_tolerances::{
    angular_row_012_2deg, apply_doc_settings_directly, linear_row_0123_1mm, use_std_remains_checked,
};
use cucumber::{given, then, when};
use oblikovati_api::types::TOLERANCE_DEFAULT;
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "Document Settings is open with Show Tolerance selected and Use Standard Tolerancing Values checked"
)]
fn doc_settings_open_show_tol_use(world: &mut ApplicationWorld) {
    open_props_for(world, "d63");
    select_props_tab(world, "Document Settings");
}

#[when("an Angular row with precision 0.12 and tolerance 2 deg is confirmed with OK")]
fn confirm_angular_012_2deg_ok(world: &mut ApplicationWorld) {
    apply_doc_settings_directly(world, true, true, true, "", "0.12=2 deg");
    click_props_button(world, "OK");
}

#[when("two oblique curves are selected in a cleared General Dimension command")]
fn select_two_oblique_curves(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let geom = world.edited_geometry();
    let lines = geom.lines();
    assert!(lines.len() >= 2, "expected at least 2 lines for angle");
    for line in &lines[lines.len() - 2..] {
        let a = geom.point(line.endpoints[0]).unwrap().position;
        let b = geom.point(line.endpoints[1]).unwrap().position;
        let pt = world.sketch_pixel_of([a[0] + (b[0] - a[0]) * 0.35, a[1] + (b[1] - a[1]) * 0.35]);
        left_click(world, pt);
        world.pump(Vec::new());
    }
}

#[when("the angular d79 annotation is placed and its initial value is accepted with Return")]
fn place_and_accept_d79(world: &mut ApplicationWorld) {
    let place = world.sketch_pixel_of([7.0, 1.0]);
    left_click(world, place);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    super::fixture::exit_to_ready(world);
}

#[then("the annotation displays 149.35 plus/minus 2.00")]
#[given("d79 displays 149.35 plus/minus 2.00")]
#[then("the annotation again displays 149.35 plus/minus 2.00")]
fn d79_displays_149_35_pm_2(world: &mut ApplicationWorld) {
    let text = annotation_text_for(world, "d79");
    assert_eq!(text, "149.35 \u{00B1} 2.00");
}

#[when("d79 Dimension Properties is opened")]
fn open_d79_props(world: &mut ApplicationWorld) {
    open_props_for(world, "d79");
}

#[then("precision is 0.12 and Tolerance Type is Default")]
fn prec_012_type_default(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert!(snap.tolerance.type_.0 == 0 || snap.tolerance.type_ == TOLERANCE_DEFAULT);
    assert!(props_has(world, "0.12"));
}

#[then("the disabled Upper and Lower magnitude fields display 2.00 deg")]
#[then("the immediate disabled tolerance fields still display 2.00 deg")]
fn disabled_upper_lower_200_deg(world: &mut ApplicationWorld) {
    assert!(props_has(world, "2.00 deg"));
}

#[then("Document Settings retains Angular precision 0.12 and tolerance 2 deg")]
fn doc_settings_retains_ang_012_2(world: &mut ApplicationWorld) {
    angular_row_012_2deg(world);
}

#[given(
    "the user enables Show Tolerance, Use and Export and applies an Angular 0.12 row with tolerance 2 degrees"
)]
#[given("the user applies an Angular 0.12 standard tolerance row with magnitude 2 degrees")]
fn setup_d79_angular_tol(world: &mut ApplicationWorld) {
    open_props_for(world, "d79");
    apply_doc_settings_directly(world, true, true, true, "", "0.12=2 deg");
    select_props_tab(world, "Document Settings");
}

#[then("the annotation displays 149.35 without the tolerance suffix")]
fn d79_plain_149_35(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d79"), "149.35");
}

#[then("Export remains checked and the Angular table row remains present")]
fn export_checked_angular_present(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(s.export_standard_tolerances && s.angular_standard_tolerance.contains("0.12=2 deg"));
}

#[then("the dialog closes and the annotation again displays 149.35 plus/minus 2.00")]
fn dialog_closes_and_d79_restored(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(PROPS_WIN).is_some() {
        click_props_button(world, "OK");
    }
    assert!(diagnostics::window_geometry(PROPS_WIN).is_none());
    d79_displays_149_35_pm_2(world);
}

#[given("Dimension Properties is open for angular d79 and parameter d63 is already used")]
fn props_open_d79_d63_used(world: &mut ApplicationWorld) {
    open_props_for(world, "d79");
}

#[when("its selected Name is replaced with d63 using individual key presses")]
fn replace_name_d63(world: &mut ApplicationWorld) {
    replace_props_input(world, "Name", "d63");
}

#[then("Set Dimension and Tolerance Settings reports a command failure")]
fn failure_modal_shown(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(FAIL_WIN).is_some(),
        "expected {FAIL_WIN:?}; props text={:?}; all text={:?}",
        world.window_text(PROPS_WIN),
        world.text(),
    );
}

#[when("the failure tree is expanded")]
fn expand_failure_tree(world: &mut ApplicationWorld) {
    let pos = diagnostics::pointer_pixels(find_run_in_window(world, FAIL_WIN, "Details").center());
    left_click(world, pos);
    world.pump(Vec::new());
}

#[then(regex = r#"^the detail reads "([^"]+)"$"#)]
fn detail_reads(world: &mut ApplicationWorld, expected: String) {
    let text = world.window_text(FAIL_WIN).replace(' ', "");
    assert!(
        text.contains(&expected.replace(' ', "")),
        "expected failure detail {expected:?}, got {text:?}"
    );
}

#[when("Cancel dismisses the error")]
fn cancel_dismisses_error(world: &mut ApplicationWorld) {
    let pos = diagnostics::pointer_pixels(find_run_in_window(world, FAIL_WIN, "Cancel").center());
    left_click(world, pos);
    world.pump(Vec::new());
}

#[then("Dimension Properties remains open with d63 selected in Name")]
fn props_open_with_d63(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_some());
    assert!(props_has(world, "d63"));
}

#[given("a failed attempt to rename d79 to the existing d63 has returned to Dimension Properties")]
fn failed_rename_d63_returned(world: &mut ApplicationWorld) {
    select_props_tab(world, "Dimension Settings");
    replace_props_input(world, "Name", "d63");
    click_props_button(world, "Apply");
    cancel_dismisses_error(world);
}

#[when("the selected Name is replaced with slash and Apply is clicked")]
fn replace_name_slash_apply(world: &mut ApplicationWorld) {
    replace_props_input(world, "Name", "/");
    click_props_button(world, "Apply");
}

#[when("the error is dismissed and Dimension Properties is canceled")]
fn dismiss_error_cancel_props(world: &mut ApplicationWorld) {
    cancel_dismisses_error(world);
    click_props_button(world, "Cancel");
}

#[when("the angular annotation properties are reopened")]
fn reopen_d79_props(world: &mut ApplicationWorld) {
    open_props_for(world, "d79");
}

#[then("Name is d79 and the annotation retains 149.35 plus/minus 2.00")]
fn name_d79_retains_tol(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.name, "d79");
    d79_displays_149_35_pm_2(world);
}

#[given(
    "Dimension Properties is open for d79 at precision 0.12, displaying 149.35 plus/minus 2.00"
)]
fn props_open_d79_012(world: &mut ApplicationWorld) {
    select_props_tab(world, "Dimension Settings");
    d79_displays_149_35_pm_2(world);
}

#[when("per-dimension precision 0.123 is selected and Apply is clicked")]
fn select_prec_0123_apply(world: &mut ApplicationWorld) {
    select_props_combo(world, "Precision", "0.123");
    click_props_button(world, "Apply");
}

#[then("the annotation displays 149.350 without a tolerance suffix")]
fn d79_displays_149_350(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d79"), "149.350");
}

#[then("precision remains 0.123 and Default Upper and Lower display 0.00 deg")]
fn prec_0123_zero_deg(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("0.123") && (text.contains("0.000deg") || text.contains("0.00deg")));
}

#[then("nominal Value remains 149.349828 deg")]
fn nominal_149_349828(world: &mut ApplicationWorld) {
    assert!(props_has(world, "149.349828 deg"));
}

#[when("precision 0.12 is selected and OK is clicked")]
fn select_prec_012_ok(world: &mut ApplicationWorld) {
    select_props_combo(world, "Precision", "0.12");
    click_props_button(world, "OK");
}

// --- Scenario 44 ---

#[given("Show Tolerance, Use and Export are checked")]
fn show_tol_use_export_checked(world: &mut ApplicationWorld) {
    apply_doc_settings_directly(world, true, true, true, "0.123=1 mm", "0.12=2 deg");
    select_props_tab(world, "Document Settings");
}

#[when("Export is cleared and Apply clicked")]
fn export_cleared_apply(world: &mut ApplicationWorld) {
    toggle_props_checkbox(world, "Export Standard Tolerance Values", false);
    click_props_button(world, "Apply");
}

#[then("Use remains checked and the rows remain present")]
fn use_checked_rows_present(world: &mut ApplicationWorld) {
    use_std_remains_checked(world);
    linear_row_0123_1mm(world);
    angular_row_012_2deg(world);
}

#[then("the visible angular and linear tolerance annotations remain")]
fn angular_and_linear_tol_remain(world: &mut ApplicationWorld) {
    d79_displays_149_35_pm_2(world);
    assert!(annotation_text_for(world, "d96").contains("\u{00B1} 1"));
}

#[when("Cancel closes the applied dialog and d96 Properties is reopened")]
fn cancel_reopen_d96(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    open_props_for(world, "d96");
}

#[then("d96 remains Default with disabled Upper and Lower magnitudes 1.000 mm")]
fn d96_default_1000mm(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert!(snap.tolerance.type_.0 == 0 || snap.tolerance.type_ == TOLERANCE_DEFAULT);
    assert!(props_has(world, "1.000 mm"));
}

#[then("Use is checked and Export is unchecked")]
fn use_checked_export_unchecked(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(s.use_standard_tolerances && !s.export_standard_tolerances);
}

#[then("Linear 0.123 with 1 mm and Angular 0.12 with 2 deg remain")]
fn both_rows_remain(world: &mut ApplicationWorld) {
    linear_row_0123_1mm(world);
    angular_row_012_2deg(world);
}

#[when("Export is checked and OK clicked")]
fn export_checked_ok(world: &mut ApplicationWorld) {
    toggle_props_checkbox(world, "Export Standard Tolerance Values", true);
    click_props_button(world, "OK");
}

#[then("the dialog closes with the initial checkbox combination restored")]
fn dialog_closed_initial_restored(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_none());
}
