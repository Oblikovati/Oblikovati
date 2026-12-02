// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 09-11, 14-15 (evaluated sizes, deviation midpoint, negative upper, reversed limits).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    PROPS_WIN, annotation_text_for, assert_apply_disabled, click_props_button,
    click_sign_button_for, find_run_in_window, open_props_for, props_has, replace_props_input,
    select_evaluated_size, select_props_combo, sign_text_for, with_state,
};
use cucumber::{given, then, when};
use oblikovati_api::types::{
    MODEL_VALUE_MEDIAN, MODEL_VALUE_NOMINAL, MODEL_VALUE_UPPER, TOLERANCE_DEVIATION,
    TOLERANCE_SYMMETRIC,
};

#[given("d50 has nominal 12,000 mm and applied Symmetric tolerance 1,000 mm")]
fn d50_symmetric_1000_open(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.name, "d50");
    assert_eq!(snap.tolerance.type_, TOLERANCE_SYMMETRIC);
    assert!(props_has(world, "12,000 mm"));
    assert!(props_has(world, "1,000 mm"));
}

#[given("d50 has nominal 12,000 mm and applied Symmetric 1,000 mm tolerance")]
fn d50_symmetric_1000_in_sketch(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d50"), "12");
    with_state(|s| s.last_dim_name = "d50".into());
}

#[when("the user select the plus evaluated-size button")]
#[when("the user select the upper evaluated-size plus icon")]
fn select_upper_eval(world: &mut ApplicationWorld) {
    select_evaluated_size(world, "Upper");
}

#[then("Value remains 12,000 mm until Apply")]
#[then("Value stays 12 mm until Apply")]
fn value_remains_12000_until_apply(world: &mut ApplicationWorld) {
    assert!(props_has(world, "12,000 mm"));
}

#[then("Value displays 13,000 mm and Apply is disabled")]
fn value_13000_apply_disabled(world: &mut ApplicationWorld) {
    assert!(props_has(world, "13,000 mm"));
    assert_apply_disabled(world);
}

#[when("the user close with Cancel and reopen the same properties")]
#[when("the user close with Cancel and reopen d50 properties")]
fn close_cancel_reopen_d50(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    open_props_for(world, "d50");
}

#[then("the plus selection and 13,000 mm are retained")]
fn plus_and_13000_retained(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.model_value_type, MODEL_VALUE_UPPER);
    assert!(props_has(world, "13,000 mm"));
}

#[when("the user select minus and click Apply")]
fn select_minus_and_apply(world: &mut ApplicationWorld) {
    select_evaluated_size(world, "Lower");
    click_props_button(world, "Apply");
}

#[then("Value displays 11,000 mm")]
#[then("Value displays 11 mm")]
fn value_displays_11000(world: &mut ApplicationWorld) {
    assert!(props_has(world, "11,000 mm"));
}

#[when("the user select the yellow nominal circle and click Apply")]
fn select_nominal_and_apply(world: &mut ApplicationWorld) {
    select_evaluated_size(world, "O");
    click_props_button(world, "Apply");
}

#[then("Value displays 12,000 mm")]
fn value_displays_12000(world: &mut ApplicationWorld) {
    assert!(props_has(world, "12,000 mm"));
}

#[then("Upper and disabled Lower both remain 1,000 mm")]
fn upper_and_disabled_lower_1000(world: &mut ApplicationWorld) {
    assert!(props_has(world, "1,000 mm"));
    let lower = find_run_in_window(world, PROPS_WIN, "Lower");
    assert_ne!(lower.alpha, u8::MAX, "expected Lower disabled");
}

#[when("the user open Dimension Properties and select Deviation")]
fn open_props_select_deviation(world: &mut ApplicationWorld) {
    open_props_for(world, "d50");
    select_props_combo(world, "Type", "Deviation");
}

#[then("Upper and Lower are both editable with separate sign controls")]
fn upper_lower_editable_with_signs(world: &mut ApplicationWorld) {
    let upper = find_run_in_window(world, PROPS_WIN, "Upper");
    let lower = find_run_in_window(world, PROPS_WIN, "Lower");
    assert_eq!(upper.alpha, u8::MAX);
    assert_eq!(lower.alpha, u8::MAX);
    assert_eq!(sign_text_for(world, "Upper"), "+");
    assert_eq!(sign_text_for(world, "Lower"), "-");
}

#[when("the user focus Lower, select its full value and enter 2")]
fn focus_lower_enter_2(world: &mut ApplicationWorld) {
    replace_props_input(world, "Lower", "2");
}

#[then("Upper plus 1,000 mm and Lower minus 2,000 mm are retained")]
#[then("Deviation plus 1,000 mm and minus 2,000 mm are retained")]
fn deviation_plus1_minus2_retained(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.tolerance.type_, TOLERANCE_DEVIATION);
    assert_eq!(sign_text_for(world, "Upper"), "+");
    assert_eq!(sign_text_for(world, "Lower"), "-");
    assert!(props_has(world, "1,000 mm"));
    assert!(props_has(world, "2,000 mm"));
}

#[when("the user select the green triangular evaluated-size control")]
fn select_median_eval(world: &mut ApplicationWorld) {
    select_evaluated_size(world, "Median");
}

#[then("Value displays 11,500 mm and Apply is disabled")]
fn value_11500_apply_disabled(world: &mut ApplicationWorld) {
    assert!(props_has(world, "11,500 mm"));
    assert_apply_disabled(world);
}

#[then("the dialog remains open with Deviation selected")]
fn dialog_open_with_deviation(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_some());
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.tolerance.type_, TOLERANCE_DEVIATION);
}

#[given("d50 uses Deviation plus 1,000 mm and minus 2,000 mm")]
#[given("d50 has nominal 12 mm and Deviation Upper +1 mm and Lower -2 mm")]
fn d50_uses_deviation_plus1_minus2(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.tolerance.type_, TOLERANCE_DEVIATION);
    assert_eq!(sign_text_for(world, "Upper"), "+");
    assert_eq!(sign_text_for(world, "Lower"), "-");
    assert!(props_has(world, "1,000 mm"));
    assert!(props_has(world, "2,000 mm"));
}

#[given("triangular evaluation displays 11,500 mm")]
fn triangular_displays_11500(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.model_value_type, MODEL_VALUE_MEDIAN);
    assert!(props_has(world, "11,500 mm"));
}

#[when("the user select minus evaluated size")]
fn select_lower_eval(world: &mut ApplicationWorld) {
    select_evaluated_size(world, "Lower");
}

#[then("Value remains 11,500 mm until Apply")]
fn value_remains_11500_until_apply(world: &mut ApplicationWorld) {
    assert!(props_has(world, "11,500 mm"));
}

#[then("Value displays 10,000 mm and Apply is disabled")]
fn value_10000_apply_disabled(world: &mut ApplicationWorld) {
    assert!(props_has(world, "10,000 mm"));
    assert_apply_disabled(world);
}

#[then("nominal evaluation is selected with Value 12,000 mm and Apply disabled")]
fn nominal_selected_12000_apply_disabled(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.model_value_type, MODEL_VALUE_NOMINAL);
    assert!(props_has(world, "12,000 mm"));
    assert_apply_disabled(world);
}

#[when("the user click the Upper sign button and Apply")]
fn click_upper_sign_and_apply(world: &mut ApplicationWorld) {
    click_sign_button_for(world, "Upper");
    click_props_button(world, "Apply");
}

#[then("Upper is -1 mm and Lower remains -2 mm without a diagnostic")]
fn upper_minus1_lower_minus2_no_diag(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Set Dimension and Tolerance Settings").is_none());
    assert_eq!(sign_text_for(world, "Upper"), "-");
    assert_eq!(sign_text_for(world, "Lower"), "-");
    assert!(props_has(world, "1,000 mm"));
    assert!(props_has(world, "2,000 mm"));
}

#[then("nominal Value remains 12 mm")]
fn nominal_value_remains_12(world: &mut ApplicationWorld) {
    assert!(props_has(world, "12,000 mm"));
}

#[given("Upper -1 mm and Lower -2 mm with upper evaluated Value 11 mm")]
fn upper_minus1_lower_minus2_eval_11(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.tolerance.type_, TOLERANCE_DEVIATION);
    assert_eq!(snap.model_value_type, MODEL_VALUE_UPPER);
    assert_eq!(sign_text_for(world, "Upper"), "-");
    assert_eq!(sign_text_for(world, "Lower"), "-");
    assert!(props_has(world, "11,000 mm"));
}

#[when("the user toggle Lower to +2 mm and click Apply")]
fn toggle_lower_plus2_and_apply(world: &mut ApplicationWorld) {
    click_sign_button_for(world, "Lower");
    click_props_button(world, "Apply");
}

#[then("the signs are retained and Apply becomes disabled without a diagnostic")]
fn signs_retained_apply_disabled_no_diag(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Set Dimension and Tolerance Settings").is_none());
    assert_eq!(sign_text_for(world, "Upper"), "-");
    assert_eq!(sign_text_for(world, "Lower"), "+");
    assert_apply_disabled(world);
}

#[when("the user select the triangular evaluated-size button and Apply")]
fn select_median_and_apply(world: &mut ApplicationWorld) {
    select_evaluated_size(world, "Median");
    click_props_button(world, "Apply");
}

#[then("Value displays 12.5 mm")]
fn value_displays_12_5(world: &mut ApplicationWorld) {
    assert!(props_has(world, "12,500 mm") || props_has(world, "12.500 mm"));
}

#[when("the user restore Upper +1 mm, Lower -2 mm and the nominal control")]
fn restore_upper_plus1_lower_minus2_nominal(world: &mut ApplicationWorld) {
    if sign_text_for(world, "Upper") != "+" {
        click_sign_button_for(world, "Upper");
    }
    if sign_text_for(world, "Lower") != "-" {
        click_sign_button_for(world, "Lower");
    }
    select_evaluated_size(world, "O");
}

#[then("Value displays 12 mm and Apply is disabled")]
fn value_12_apply_disabled(world: &mut ApplicationWorld) {
    assert!(props_has(world, "12,000 mm"));
    assert_apply_disabled(world);
}

#[then("the dialog closes and the annotation displays 12")]
fn dialog_closes_annotation_12(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_none());
    assert_eq!(annotation_text_for(world, "d50"), "12");
}
