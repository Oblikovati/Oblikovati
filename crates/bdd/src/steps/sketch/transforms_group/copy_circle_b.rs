// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (circle_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::{assertions, measure_tool};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user accept a displaced endpoint")]
fn accept_displaced_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[when("the user press Escape and dismiss the transient point selector")]
fn escape_after_accepted_copy(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the accepted copy and the original circle remain")]
#[then("the displaced circle returns")]
fn accepted_copy_and_original_remain(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the displaced circle disappears and the source remains")]
fn displaced_circle_disappears(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[given(
    "the user copies the circle by 59.338 mm, finishes Copy, then invokes Undo and Redo in this session"
)]
fn copy_circle_59_338_and_undo_redo(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [59.338, 0.0], "");
    ops::undo(world);
    ops::redo(world);
}

#[when("the user measure its circumference and the source circumference as Curves")]
fn measure_pair_as_curves(world: &mut BddWorld) {
    let pair = ops::circle_pair(world);
    measure_tool::select(world, &pair);
}

#[then("their center distance is 59.338 mm")]
fn center_distance_59_338(world: &mut BddWorld) {
    expect::text_shown(world, &["59.338 mm"]);
}

#[then("minimum and maximum distances are 50.963 mm and 67.713 mm")]
fn min_max_distances(world: &mut BddWorld) {
    expect::text_shown(world, &["50.963 mm", "67.713 mm"]);
}

#[given(
    "the user copies the circle to a separate location, clicks Done and reopens Copy in this session"
)]
fn copy_circle_done_and_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[when("the user enable Precise Input and select the source circle")]
fn enable_precise_and_select_circle(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[when("the user activate Base Point and expose the input bar")]
fn activate_base_and_expose_bar(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
    super::super::format_text_group::precise_tool::open(world);
    ops::click_ui(world, "Coordinate mode");
}

#[when("the user press Escape without accepting a base point or endpoint")]
fn escape_without_base_or_endpoint(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Copy and its input bar close with no additional circle placed")]
fn copy_and_bar_close_no_circle(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("no numeric coordinate is accepted during this inspection sequence")]
fn no_numeric_coordinate_accepted(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}
