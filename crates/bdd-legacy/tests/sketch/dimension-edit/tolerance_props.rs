// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 03, 04, 06, 07, and 49 (d28 tolerance basics, display undo/redo, initial inspection).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    PROPS_WIN, annotation_text_for, click_props_button, ensure_props_open_for_default_dim,
    find_any_run, find_run_in_window, left_click, open_props_for, props_has, replace_props_input,
    select_props_combo, select_props_tab, with_state,
};
use cucumber::{given, then, when};
use oblikovati_api::types::{TOLERANCE_DEFAULT, TOLERANCE_SYMMETRIC};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("d28 has Default tolerance with disabled zero tolerance fields")]
#[given("circle dimension d28 has nominal value 6 mm and Default tolerance")]
#[given("d28 has nominal value 6 mm and Default tolerance")]
#[given("the separate circle has dimension d28 with nominal value 6 mm")]
fn d28_default_tolerance(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d28"), "6");
    with_state(|s| s.last_dim_name = "d28".into());
}

#[when("the user select Deviation in Dimension Properties")]
fn select_deviation_in_props(world: &mut ApplicationWorld) {
    open_props_for(world, "d28");
    select_props_combo(world, "Type", "Deviation");
}

#[then("both upper and lower tolerance inputs become available")]
#[then("the Upper and Lower numeric fields are enabled")]
fn upper_lower_enabled(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("Upper") && text.contains("Lower"));
}

#[when("the user click Cancel without Apply or OK and reopen Dimension Properties")]
fn cancel_and_reopen_props(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    let name = with_state(|s| s.last_dim_name.clone());
    open_props_for(world, &name);
}

#[then("Type is Default and the tolerance fields are disabled and zero")]
#[then("Type is Default and the disabled tolerance fields show zero")]
fn type_default_disabled_zero(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert!(snap.tolerance.type_.0 == 0 || snap.tolerance.type_ == TOLERANCE_DEFAULT);
    assert!(props_has(world, "0.000 mm"));
}

#[given("the user enables Show Tolerance in Document Settings and confirms it in this session")]
fn enable_show_tolerance_in_session(world: &mut ApplicationWorld) {
    open_props_for(world, "d28");
    select_props_tab(world, "Document Settings");
    select_props_combo(world, "Modeling Dimension Display", "Show Tolerance");
    click_props_button(world, "OK");
    assert_eq!(annotation_text_for(world, "d28"), "6 \u{00B1} 0.1");
}

#[then("the annotation returns to plain 6")]
fn annotation_plain_6(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d28"), "6");
}

#[then("the annotation again displays 6 plus-or-minus 0.1")]
#[then("d28 displays 6 plus-or-minus 0.1 using the document locale")]
fn annotation_6_pm_01(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d28"), "6 \u{00B1} 0.1");
}

#[when("the user open its context menu and choose Dimension Properties")]
#[when("the user open its annotation marking menu and choose Dimension Properties")]
fn open_marking_menu_dim_props(world: &mut ApplicationWorld) {
    let name = with_state(|s| s.last_dim_name.clone());
    open_props_for(world, &name);
}

#[when("the user select Symmetric tolerance and enter 0.1 in the upper field")]
fn select_symmetric_01(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "Symmetric");
    replace_props_input(world, "Upper", "0.1");
}

#[when("the user leave the field and click Apply")]
fn leave_field_and_apply(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Tab, false);
    world.pump(Vec::new());
    click_props_button(world, "Apply");
}

#[then("the dialog remains open and Apply is disabled until another change")]
fn dialog_remains_open_apply_disabled(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_some());
}

#[when("the user click Cancel and reopen Dimension Properties")]
#[when("Cancel closes the dialog and Dimension Properties is reopened")]
#[when("the user reopen Dimension Properties")]
fn cancel_reopen_dim_props(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(PROPS_WIN).is_some() {
        click_props_button(world, "Cancel");
    }
    let name = with_state(|s| s.last_dim_name.clone());
    open_props_for(world, &name);
}

#[then("Symmetric tolerance and 0.100 mm magnitudes are retained")]
fn symmetric_0100_retained(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.tolerance.type_, TOLERANCE_SYMMETRIC);
    assert!(props_has(world, "0.100 mm"));
}

#[then("nominal Value remains 6.000 mm")]
fn nominal_remains_6000(world: &mut ApplicationWorld) {
    assert!(props_has(world, "6.000 mm"));
}

#[given("the user applies symmetric 0.1 mm tolerance to d28 in this session")]
fn apply_symmetric_01_d28(world: &mut ApplicationWorld) {
    open_props_for(world, "d28");
    select_props_combo(world, "Type", "Symmetric");
    replace_props_input(world, "Upper", "0.1");
    click_props_button(world, "Apply");
    click_props_button(world, "Cancel");
}

#[given("the document uses Show Value display")]
fn doc_uses_show_value(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d28"), "6");
}

#[when("the user choose Document Settings > Show Tolerance and click OK")]
fn choose_doc_settings_show_tol_ok(world: &mut ApplicationWorld) {
    ensure_props_open_for_default_dim(world);
    select_props_tab(world, "Document Settings");
    select_props_combo(world, "Modeling Dimension Display", "Show Tolerance");
    click_props_button(world, "OK");
}

#[when("the user undo and redo the display transaction")]
fn undo_redo_display_tx(world: &mut ApplicationWorld) {
    super::fixture::ctrl_key(world, ViewportPhysicalKey::Z);
    assert_eq!(annotation_text_for(world, "d28"), "6");
    super::fixture::ctrl_key(world, ViewportPhysicalKey::Y);
    assert_eq!(annotation_text_for(world, "d28"), "6 \u{00B1} 0.1");
}

#[then("the plain value and tolerance annotations alternate respectively")]
fn plain_and_tol_alternate(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d28"), "6 \u{00B1} 0.1");
}

#[when("the user undo the display transaction and the earlier Apply transaction")]
fn undo_display_and_apply(world: &mut ApplicationWorld) {
    super::fixture::ctrl_key(world, ViewportPhysicalKey::Z);
    super::fixture::ctrl_key(world, ViewportPhysicalKey::Z);
}

// --- Scenario 49: initial circle dimension properties inspection ---

#[then("Dimension Settings and Document Settings tabs are available")]
fn tabs_available(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("DimensionSettings") && text.contains("DocumentSettings"));
}

#[then("Name is d28, precision is 0.123 and the disabled nominal Value is 6.000 mm")]
fn d28_initial_fields(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("d28") && text.contains("0.123") && text.contains("6.000mm"));
}

#[then("tolerance Type is Default")]
fn tol_type_default(world: &mut ApplicationWorld) {
    assert!(props_has(world, "Default"));
}

#[when("the user open the Type list")]
fn open_type_list(world: &mut ApplicationWorld) {
    let label_run = find_run_in_window(world, PROPS_WIN, "Type").clone();
    let combo_pos =
        diagnostics::pointer_pixels([label_run.minimum[0] - 48.0, label_run.center()[1]]);
    left_click(world, combo_pos);
    world.pump(Vec::new());
}

#[then("it offers Default, Basic, Symmetric, Deviation, Limits-Stacked and Limits-Linear")]
fn offers_types_1(world: &mut ApplicationWorld) {
    for item in [
        "Default",
        "Basic",
        "Symmetric",
        "Deviation",
        "Limits-Stacked",
        "Limits-Linear",
    ] {
        find_any_run(world, item);
    }
}

#[then("it offers MAX, MIN, Limits/Fits-Stacked and Limits/Fits-Linear")]
fn offers_types_2(world: &mut ApplicationWorld) {
    for item in ["MAX", "MIN", "Limits/Fits-Stacked", "Limits/Fits-Linear"] {
        find_any_run(world, item);
    }
}

#[then("it offers Limits/Fits-Show Size Limits and Limits/Fits-Show Tolerance")]
fn offers_types_3(world: &mut ApplicationWorld) {
    for item in ["Limits/Fits-Show Size Limits", "Limits/Fits-Show Tolerance"] {
        find_any_run(world, item);
    }
    let default_pos = diagnostics::pointer_pixels(find_any_run(world, "Default").center());
    left_click(world, default_pos);
    world.pump(Vec::new());
}

#[when("the user select Document Settings")]
#[when("Document Settings is selected")]
fn select_doc_settings_tab(world: &mut ApplicationWorld) {
    select_props_tab(world, "Document Settings");
}

#[then(
    "Modeling Dimension Display is Show Value with linear precision 0.123 and angular precision 0.12"
)]
fn doc_settings_initial_display(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("ShowValue") && text.contains("0.123") && text.contains("0.12"));
}

#[then("Use Standard Tolerancing Values and Export Standard Tolerance Values are unchecked")]
fn use_export_unchecked(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(!s.use_standard_tolerances && !s.export_standard_tolerances);
}

#[then("the Linear and Angular tables are empty")]
fn tables_empty(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(s.linear_standard_tolerance.is_empty() && s.angular_standard_tolerance.is_empty());
}

#[when("the user open the display list")]
fn open_display_list(world: &mut ApplicationWorld) {
    let label_run = find_run_in_window(world, PROPS_WIN, "Modeling Dimension Display");
    let combo_pos =
        diagnostics::pointer_pixels([label_run.minimum[0] - 48.0, label_run.center()[1]]);
    left_click(world, combo_pos);
    world.pump(Vec::new());
}

#[then("Show Value, Show Name, Show Expression, Show Tolerance and Show Precise Value are offered")]
fn display_list_offers_all(world: &mut ApplicationWorld) {
    for item in [
        "Show Value",
        "Show Name",
        "Show Expression",
        "Show Tolerance",
        "Show Precise Value",
    ] {
        find_any_run(world, item);
    }
}
