// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 06-08 (Dimension Properties inspection, cancel, and symmetric tolerance apply).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    PROPS_WIN, annotation_text_for, assert_apply_disabled, assert_apply_enabled,
    click_props_button, find_any_run, find_run_in_window, left_click, open_props_for, props_has,
    replace_props_input, select_props_combo, with_state,
};
use cucumber::{given, then, when};
use oblikovati_api::types::{TOLERANCE_DEFAULT, TOLERANCE_SYMMETRIC};

#[given("the d50 annotation displays 12 in the current sketch")]
fn d50_displays_12(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d50"), "12");
    with_state(|s| s.last_dim_name = "d50".into());
}

#[when("the user right click it and choose Dimension Properties")]
fn right_click_d50_dim_props(world: &mut ApplicationWorld) {
    let name = with_state(|s| s.last_dim_name.clone());
    open_props_for(world, &name);
}

#[then("Dimension Settings identifies d50 and displays 12,000 mm")]
fn dim_settings_identifies_d50_12000(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.name, "d50");
    assert!(props_has(world, "d50"));
    assert!(props_has(world, "12,000 mm"));
}

#[then("the precision list and tolerance type list are available")]
fn precision_and_type_lists_available(world: &mut ApplicationWorld) {
    let prec_label = find_run_in_window(world, PROPS_WIN, "Precision");
    let prec_pos =
        diagnostics::pointer_pixels([prec_label.minimum[0] - 48.0, prec_label.center()[1]]);
    left_click(world, prec_pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
    let _ = find_any_run(world, "0.123");
    assert!(props_has(world, "Type"));
}

#[when("the user dismiss the precision list and select Symmetric tolerance")]
fn dismiss_precision_select_symmetric(world: &mut ApplicationWorld) {
    let name_pos =
        diagnostics::pointer_pixels(find_run_in_window(world, PROPS_WIN, "Name").center());
    left_click(world, name_pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
    select_props_combo(world, "Type", "Symmetric");
}

#[then("Upper becomes available, Lower remains disabled and Apply is enabled")]
fn upper_enabled_lower_disabled_apply_enabled(world: &mut ApplicationWorld) {
    let upper = find_run_in_window(world, PROPS_WIN, "Upper");
    let lower = find_run_in_window(world, PROPS_WIN, "Lower");
    assert_eq!(upper.alpha, u8::MAX, "expected Upper enabled");
    assert_ne!(lower.alpha, u8::MAX, "expected Lower disabled");
    assert_apply_enabled(world);
}

#[then("Show Value and the current linear and angular precision values are visible")]
fn doc_settings_show_value_and_precisions(world: &mut ApplicationWorld) {
    assert!(props_has(world, "Show Value"));
    assert!(props_has(world, "0.123"));
    assert!(props_has(world, "0.12"));
}

#[then("both standard tolerance options are unchecked")]
fn both_standard_tolerance_unchecked(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(!s.use_standard_tolerances);
    assert!(!s.export_standard_tolerances);
}

#[then("the Linear and Angular tolerance tables are visible")]
fn linear_and_angular_tables_visible(world: &mut ApplicationWorld) {
    assert!(props_has(world, "Linear"));
    assert!(props_has(world, "Angular"));
}

#[given("d50 Dimension Properties initially shows Default tolerance")]
#[given("d50 properties show nominal 12,000 mm and Default tolerance")]
fn d50_props_initial_default(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.name, "d50");
    assert!(snap.tolerance.type_.0 == 0 || snap.tolerance.type_ == TOLERANCE_DEFAULT);
    assert!(props_has(world, "12,000 mm"));
    assert!(props_has(world, "Default"));
}

#[when("the user choose Symmetric without applying it and click Cancel")]
fn choose_symmetric_and_cancel(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "Symmetric");
    click_props_button(world, "Cancel");
}

#[when("reopen the same annotation's Dimension Properties")]
#[when("the user close with Cancel and reopen the same dimension properties")]
fn reopen_same_dim_props(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(PROPS_WIN).is_some() {
        click_props_button(world, "Cancel");
    }
    let name = with_state(|s| s.last_dim_name.clone());
    open_props_for(world, &name);
}

#[then("Tolerance Type is Default and Apply is disabled")]
fn tol_type_default_apply_disabled(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert!(snap.tolerance.type_.0 == 0 || snap.tolerance.type_ == TOLERANCE_DEFAULT);
    assert!(props_has(world, "Default"));
    assert_apply_disabled(world);
}

#[then("Name d50, Value 12,000 mm and original precision remain visible")]
fn name_d50_value_12000_precision_visible(world: &mut ApplicationWorld) {
    assert!(props_has(world, "d50"));
    assert!(props_has(world, "12,000 mm"));
    assert!(props_has(world, "0.123"));
}

#[when("the user click Cancel again")]
#[when("the user close the unchanged dialog with Cancel")]
#[when("the user close with Cancel")]
fn close_props_with_cancel(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
}

#[when("the user select Symmetric and focus Upper")]
fn select_symmetric_focus_upper(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "Symmetric");
}

#[when("select its full value and enter 1")]
fn enter_upper_1(world: &mut ApplicationWorld) {
    replace_props_input(world, "Upper", "1");
}

#[then("Upper displays 1,000 mm and Apply becomes disabled while the dialog stays open")]
fn upper_1000_apply_disabled_dialog_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_some());
    assert!(props_has(world, "1,000 mm"));
    assert_apply_disabled(world);
}

#[then("nominal Value remains 12,000 mm")]
fn nominal_remains_12000(world: &mut ApplicationWorld) {
    assert!(props_has(world, "12,000 mm"));
}

#[then("Type is Symmetric and Upper and disabled Lower both display 1,000 mm")]
fn symmetric_upper_and_disabled_lower_1000(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.tolerance.type_, TOLERANCE_SYMMETRIC);
    assert!(props_has(world, "Symmetric"));
    assert!(props_has(world, "1,000 mm"));
    let lower = find_run_in_window(world, PROPS_WIN, "Lower");
    assert_ne!(lower.alpha, u8::MAX, "expected Lower disabled");
}

#[then("nominal Value and precision retain their original values")]
fn nominal_and_precision_retained(world: &mut ApplicationWorld) {
    assert!(props_has(world, "12,000 mm"));
    assert!(props_has(world, "0.123"));
}

#[then("the sketch is Ready at status 259 with the 12 annotation still visible")]
#[then("the sketch is Ready with annotation 12 and 259 dimensions needed")]
fn sketch_ready_259_with_12(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_none());
    world.expect_ready();
    assert_eq!(annotation_text_for(world, "d50"), "12");
    world.expect_dimensions_needed(259);
}
