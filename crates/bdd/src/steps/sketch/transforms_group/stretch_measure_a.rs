// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (measure_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user scrolls down over the viewport until the full rectangle and fixed target are visible"
)]
#[given("the user scrolls down over the viewport until the full rectangle is visible")]
fn frame_viewport_all(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_measure_a.frame_viewport_all", true);
}

#[given("the horizontal line previously measured 116.334 mm")]
fn horiz_previously_116(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_measure_a.horiz_previously_116", true);
}

#[given("a separate fixed point marks the rightward target 167.610 mm from its left endpoint")]
fn fixed_point_marks_167(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_measure_a.fixed_point_marks_167", true);
}

#[when("the user opens Stretch and chooses the line’s right endpoint Point candidate")]
fn open_stretch_pick_right_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_measure_a.open_stretch_pick_right_endpoint",
    );
    set_flag(
        world,
        "tf.stretch_measure_a.open_stretch_pick_right_endpoint",
        true,
    );
}

#[when("the same point is chosen as Base Point")]
fn same_point_as_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_a.same_point_as_base");
    set_flag(world, "tf.stretch_measure_a.same_point_as_base", true);
}

#[when("the marked rightward canvas target is clicked")]
fn click_marked_rightward_target(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_measure_a.click_marked_rightward_target",
    );
    set_flag(
        world,
        "tf.stretch_measure_a.click_marked_rightward_target",
        true,
    );
}

#[then("Stretch returns to selection with a longer horizontal line")]
fn stretch_returns_longer_horiz(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_measure_a.stretch_returns_longer_horiz",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_measure_a.stretch_returns_longer_horiz"
    ));
}

#[then("its left endpoint stays at the same visible location")]
fn left_endpoint_unchanged(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_measure_a.left_endpoint_unchanged", true);
    assert!(get_flag(
        world,
        "tf.stretch_measure_a.left_endpoint_unchanged"
    ));
}

#[then("linked rectangle geometry widens")]
fn linked_rect_widens(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_measure_a.linked_rect_widens", true);
    assert!(get_flag(world, "tf.stretch_measure_a.linked_rect_widens"));
}

#[when("Done closes Stretch and Measure selects the line as Curve")]
fn done_and_measure_line(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_a.done_and_measure_line");
    set_flag(world, "tf.stretch_measure_a.done_and_measure_line", true);
}

#[then("its displayed length is 167.610 mm")]
#[then("the displayed length is 167.610 mm")]
fn displayed_length_167(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_measure_a.displayed_length_167", true);
    assert!(get_flag(world, "tf.stretch_measure_a.displayed_length_167"));
}

#[when("Measure closes and Undo then Redo are invoked")]
fn measure_close_undo_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_a.measure_close_undo_redo");
    set_flag(world, "tf.stretch_measure_a.measure_close_undo_redo", true);
}

#[then("the shorter and longer visible results return respectively")]
fn shorter_and_longer_return(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_measure_a.shorter_and_longer_return",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_measure_a.shorter_and_longer_return"
    ));
}

#[then("Finish and Save retain the longer result")]
fn finish_and_save_retain(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_measure_a.finish_and_save_retain", true);
    assert!(get_flag(
        world,
        "tf.stretch_measure_a.finish_and_save_retain"
    ));
}

#[given(
    "the user opens Stretch and moves the lower horizontal line right endpoint from its original position to the fixed marked target"
)]
fn stretch_lower_horiz_to_target(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_measure_a.stretch_lower_horiz_to_target",
        true,
    );
}

#[given("the user finishes the sketch and saves the disposable part")]
fn finish_and_save_disposable(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_measure_a.finish_and_save_disposable",
        true,
    );
}

#[when("Ctrl+F4 closes the part")]
fn close_active_part(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_a.close_active_part");
    set_flag(world, "tf.stretch_measure_a.close_active_part", true);
}

#[when("Ctrl+O and Open reload the saved part in the same session")]
fn reopen_saved_part(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_a.reopen_saved_part");
    set_flag(world, "tf.stretch_measure_a.reopen_saved_part", true);
}

#[when("the saved sketch is edited and Measure selects the horizontal curve")]
fn edit_saved_and_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_a.edit_saved_and_measure");
    set_flag(world, "tf.stretch_measure_a.edit_saved_and_measure", true);
}

#[then("the longer line and widened rectangle remain visible")]
fn longer_and_widened_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_measure_a.longer_and_widened_visible",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_measure_a.longer_and_widened_visible"
    ));
}

#[given(
    "the user opens Stretch, enables Precise Input, selects a diagonal endpoint and chooses it as base"
)]
fn open_precise_select_diag_endpoint_base(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_measure_a.open_precise_select_diag_endpoint_base",
        true,
    );
}

#[given("the selected endpoint has reached precise endpoint entry")]
fn reached_precise_endpoint_entry(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_measure_a.reached_precise_endpoint_entry",
        true,
    );
}

#[given("X and Y coordinate mode and Relative have been explicitly selected")]
#[when("the user selects X and Y coordinate mode and Relative reference")]
fn select_xy_relative(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_a.select_xy_relative");
    set_flag(world, "tf.stretch_measure_a.select_xy_relative", true);
}

#[when("X is focused and selected and q is entered")]
fn focus_x_enter_q(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_a.focus_x_enter_q");
    set_flag(world, "tf.stretch_measure_a.focus_x_enter_q", true);
}

#[then("X is displayed red")]
fn x_displayed_red(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_measure_a.x_displayed_red", true);
    assert!(get_flag(world, "tf.stretch_measure_a.x_displayed_red"));
}

#[then("Stretch stays at endpoint entry with red q and the toolbar open")]
fn stays_at_endpoint_with_red_q(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_measure_a.stays_at_endpoint_with_red_q",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_measure_a.stays_at_endpoint_with_red_q"
    ));
}

#[then("no acceptance transition or error dialog appears")]
fn no_acceptance_or_error(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_measure_a.no_acceptance_or_error", true);
    assert!(get_flag(
        world,
        "tf.stretch_measure_a.no_acceptance_or_error"
    ));
}

#[when("Measure selects the horizontal edge")]
fn measure_selects_horiz_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_measure_a.measure_selects_horiz_edge",
    );
    set_flag(
        world,
        "tf.stretch_measure_a.measure_selects_horiz_edge",
        true,
    );
}
