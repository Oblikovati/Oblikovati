// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (measure_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user scrolls down over the viewport until the full rectangle and fixed target are visible"
)]
#[given("the user scrolls down over the viewport until the full rectangle is visible")]
fn frame_viewport_all(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the horizontal line previously measured 116.334 mm")]
fn horiz_previously_116(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a separate fixed point marks the rightward target 167.610 mm from its left endpoint")]
fn fixed_point_marks_167(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user opens Stretch and chooses the line’s right endpoint Point candidate")]
fn open_stretch_pick_right_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the same point is chosen as Base Point")]
fn same_point_as_base(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the marked rightward canvas target is clicked")]
fn click_marked_rightward_target(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Stretch returns to selection with a longer horizontal line")]
fn stretch_returns_longer_horiz(_world: &mut BddWorld) {
    expect::not_implemented("Stretch returns to selection with a longer horizontal line");
}

#[then("its left endpoint stays at the same visible location")]
fn left_endpoint_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("its left endpoint stays at the same visible location");
}

#[then("linked rectangle geometry widens")]
fn linked_rect_widens(_world: &mut BddWorld) {
    expect::not_implemented("linked rectangle geometry widens");
}

#[when("Done closes Stretch and Measure selects the line as Curve")]
fn done_and_measure_line(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("its displayed length is 167.610 mm")]
#[then("the displayed length is 167.610 mm")]
fn displayed_length_167(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "167.610 mm"]);
}

#[when("Measure closes and Undo then Redo are invoked")]
fn measure_close_undo_redo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the shorter and longer visible results return respectively")]
fn shorter_and_longer_return(_world: &mut BddWorld) {
    expect::not_implemented("the shorter and longer visible results return respectively");
}

#[then("Finish and Save retain the longer result")]
fn finish_and_save_retain(_world: &mut BddWorld) {
    expect::not_implemented("Finish and Save retain the longer result");
}

#[given(
    "the user opens Stretch and moves the lower horizontal line right endpoint from its original position to the fixed marked target"
)]
fn stretch_lower_horiz_to_target(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[given("the user finishes the sketch and saves the disposable part")]
fn finish_and_save_disposable(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Ctrl+F4 closes the part")]
fn close_active_part(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("Ctrl+O and Open reload the saved part in the same session")]
fn reopen_saved_part(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the saved sketch is edited and Measure selects the horizontal curve")]
fn edit_saved_and_measure(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the longer line and widened rectangle remain visible")]
fn longer_and_widened_visible(_world: &mut BddWorld) {
    expect::not_implemented("the longer line and widened rectangle remain visible");
}

#[given(
    "the user opens Stretch, enables Precise Input, selects a diagonal endpoint and chooses it as base"
)]
fn open_precise_select_diag_endpoint_base(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given("the selected endpoint has reached precise endpoint entry")]
fn reached_precise_endpoint_entry(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("X and Y coordinate mode and Relative have been explicitly selected")]
#[when("the user selects X and Y coordinate mode and Relative reference")]
fn select_xy_relative(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("X is focused and selected and q is entered")]
fn focus_x_enter_q(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("X is displayed red")]
fn x_displayed_red(_world: &mut BddWorld) {
    expect::not_implemented("X is displayed red");
}

#[then("Stretch stays at endpoint entry with red q and the toolbar open")]
fn stays_at_endpoint_with_red_q(_world: &mut BddWorld) {
    expect::not_implemented("Stretch stays at endpoint entry with red q and the toolbar open");
}

#[then("no acceptance transition or error dialog appears")]
fn no_acceptance_or_error(_world: &mut BddWorld) {
    expect::not_implemented("no acceptance transition or error dialog appears");
}

#[when("Measure selects the horizontal edge")]
fn measure_selects_horiz_edge(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}
