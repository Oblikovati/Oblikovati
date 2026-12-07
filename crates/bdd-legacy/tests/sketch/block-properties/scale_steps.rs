// SPDX-License-Identifier: GPL-2.0-only
//! Scale checkbox, zero retention, and out-of-range validation steps for `block-properties`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};

#[given("Scale is unchecked with disabled 1,00 value")]
#[then("Scale remains unchecked with disabled 1,00 value")]
#[then("Scale is unchecked with disabled 1,00 value")]
fn scale_unchecked_100(world: &mut ApplicationWorld) {
    let val = scale_value_text(world);
    assert!(
        val.contains("1.00") || val.contains("1,00"),
        "scale: {val:?}"
    );
    let target = last_target();
    let ordinal = if target.ends_with(":1") { 1 } else { 2 };
    assert_eq!(block_instance(world, ordinal).line_scale(), None);
}

#[when("the user select Dashed line type and check Scale")]
fn select_dashed_check_scale(world: &mut ApplicationWorld) {
    choose_combo(world, "Line Type", "Dashed");
    click_scale_checkbox(world);
}

#[when("the user enter 0 and click Apply")]
fn enter_0_and_apply(world: &mut ApplicationWorld) {
    focus_and_select_scale(world);
    type_text(world, "0");
    click_props_button(world, "Apply");
}

#[then("no validation message appears and Scale remains checked with 0,00")]
fn no_warning_scale_checked_0(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(WARNING_WIN).is_none());
    assert_eq!(block_instance(world, 2).line_scale(), Some(0.0));
}

#[when("the user focus Scale and select its entire value")]
fn focus_and_select_scale_step(world: &mut ApplicationWorld) {
    focus_and_select_scale(world);
}

#[when("the user presses minus and 1 as separate keys")]
fn press_minus_and_1(world: &mut ApplicationWorld) {
    type_text(world, "-");
    type_text(world, "1");
}

#[then("-1 is displayed in red")]
fn minus_one_in_red(world: &mut ApplicationWorld) {
    let list = diagnostics::window_draw_list(PROPS_WIN).expect("Geometry Properties");
    let label = run_in_win(world, PROPS_WIN, "Scale");
    let run = world
        .frame
        .runs
        .iter()
        .find(|r| {
            r.list == list
                && (r.center()[1] - label.center()[1]).abs() < 8.
                && r.text.contains("-1")
        })
        .expect("expected -1 in Scale field");
    assert!(
        run.color[0] > 180 && run.color[1] < 90 && run.color[2] < 90,
        "expected red text for -1, got {:?}",
        run.color
    );
}

#[when("the user dismiss the warning with OK")]
fn dismiss_warning_ok(world: &mut ApplicationWorld) {
    let pos = diagnostics::pointer_pixels(run_in_win(world, WARNING_WIN, "OK").center());
    synthetic_click(world, pos);
    settle(world);
    assert!(diagnostics::window_geometry(WARNING_WIN).is_none());
}

#[then("-1 is selected for correction and Apply remains enabled")]
fn minus_one_selected_apply_enabled(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_input_active(PROPS_WIN, "##line-scale"));
    assert!(scale_value_text(world).contains("-1"));
    assert!(world.run_is_enabled("Apply"));
}

#[when("the user type 1, uncheck Scale and click Apply")]
fn type_1_uncheck_scale_apply(world: &mut ApplicationWorld) {
    type_text(world, "1");
    click_scale_checkbox(world);
    click_props_button(world, "Apply");
}

#[then("Scale is unchecked with disabled value 1 and Apply is disabled")]
fn scale_unchecked_1_apply_disabled(world: &mut ApplicationWorld) {
    let val = scale_value_text(world);
    assert!(val.contains('1'), "expected disabled value 1, got {val:?}");
    assert_eq!(block_instance(world, 2).line_scale(), None);
    assert!(!world.run_is_enabled("Apply"));
}

#[then("the dialog stays open with Dashed, Red and Default line weight")]
fn dialog_open_dashed_red_default_weight(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_some());
    expect_control_value(world, "Line Type", "Dashed");
    expect_control_value(world, "Line Color", "Red");
    expect_control_value(world, "Line Weight", "Default");
}

// Scenario 07
#[when("the user open Geometry Properties for Block1:2, select Dashed line type and check Scale")]
fn open_block1_2_dashed_scale(world: &mut ApplicationWorld) {
    open_browser_properties(world, "Block1:2");
    choose_combo(world, "Line Type", "Dashed");
    click_scale_checkbox(world);
}

#[then("the value input and Apply become enabled")]
fn value_input_and_apply_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Apply"));
    focus_and_select_scale(world);
    assert!(diagnostics::window_input_active(PROPS_WIN, "##line-scale"));
}

#[when("the user focus Scale, select the full value and type 0")]
fn focus_select_type_0(world: &mut ApplicationWorld) {
    focus_and_select_scale(world);
    type_text(world, "0");
}

#[then("no validation message appears and Apply becomes disabled")]
fn no_warning_apply_disabled(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(WARNING_WIN).is_none());
    assert!(!world.run_is_enabled("Apply"));
}

#[then("the dialog remains open with 0 displayed")]
fn dialog_open_with_0(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_some());
    assert_eq!(scale_value_text(world).trim(), "0");
}

#[when("the user close with Cancel and reopen the same instance properties")]
fn close_cancel_reopen_same_instance(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    let target = last_target();
    open_browser_properties(world, &target);
}

#[then("Scale remains checked and displays 0,00")]
fn scale_checked_displays_000(world: &mut ApplicationWorld) {
    assert_eq!(block_instance(world, 2).line_scale(), Some(0.0));
    let val = scale_value_text(world);
    assert!(
        val.contains("0.00") || val.contains("0,00"),
        "scale: {val:?}"
    );
}

#[then("Dashed, Red and Default line weight remain displayed")]
fn dashed_red_default_weight_remain(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Type", "Dashed");
    expect_control_value(world, "Line Color", "Red");
    expect_control_value(world, "Line Weight", "Default");
}
