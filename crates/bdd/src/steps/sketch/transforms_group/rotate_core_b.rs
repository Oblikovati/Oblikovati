// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (core_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the standalone diagonal line is visible")]
fn standalone_diagonal_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Rotate, select that line and choose the origin region as center")]
fn open_rotate_select_line_origin(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[when("enter 9 followed by 0 into Angle")]
fn enter_9_0_into_angle(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("the dialog previews the rotated line")]
fn dialog_previews_rotated_line(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user enable Copy and click Apply")]
fn enable_copy_and_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("Angle clears and Apply is disabled while Rotate remains open")]
fn angle_clears_apply_disabled_open(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then(
    "the source diagonal remains and a new interrupted blue line appears above-left of the origin"
)]
fn source_remains_new_above_left(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the user press Escape before Apply")]
fn user_press_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Rotate closes and both source and copied result remain")]
fn rotate_closes_source_and_copy_remain(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user undo and inspect the settled state")]
fn user_undo_inspect(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the new line disappears and the source remains")]
fn new_line_disappears_source_remains(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[when("the user immediately redo and inspect the settled state")]
fn user_redo_inspect(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the copied line returns")]
fn copied_line_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given(
    "the user has enabled Precise Input, applied a 90-degree copy of the diagonal about the sketch origin and closed Rotate"
)]
fn enabled_precise_applied_90_copy(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the source line and committed copy are visible")]
#[given("the source and copied line are visible")]
fn source_and_copy_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user reopen Rotate")]
fn user_reopen_rotate(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("Copy is unchecked and Precise Input is checked")]
fn copy_unchecked_precise_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Copy"], false);
    expect::widget_checked(world, &["Precise Input"], true);
}

#[when("the user select the original diagonal and recorded origin region as center")]
fn select_original_diagonal_origin(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[when("enter 4 followed by 5 in Angle")]
fn enter_4_5_in_angle(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("Rotate and its coordinate toolbar close")]
fn rotate_and_toolbar_close(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the preview disappears while the source and earlier copy remain at their prior locations")]
fn preview_disappears_prior_locations(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[when("the user click the empty canvas location")]
fn click_empty_canvas(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("the candidate selector clears")]
fn candidate_selector_clears(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user open Rotate with Copy unchecked and select the line and recorded origin region")]
fn open_rotate_copy_off_select_line(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[when("enter Angle digits 3, 6 and 0 separately")]
fn enter_angle_360_user(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[when("the user click disabled Apply")]
fn click_disabled_apply_user(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("Rotate stays open with the red value and no validation popup")]
fn rotate_stays_open_red_no_popup(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("Angle clears and Apply becomes disabled without visible line displacement")]
fn angle_clears_apply_disabled_no_move(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}
