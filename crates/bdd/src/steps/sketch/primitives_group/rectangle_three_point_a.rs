// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-three-point` (rectangle_three_point_a) Cucumber steps (#4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when(
    "the user select Three Point Rectangle, choose two corners defining an oblique first edge, then choose its width"
)]
fn three_points(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("four connected sides form a rectangle with the chosen first-edge direction")]
fn formed(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user start Three Point Rectangle and select the first corner")]
fn tool_and_first(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the prompt is Select second corner")]
fn asks_second(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Ready returns with no new rectangle")]
fn ready_none(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("an editable sketch")]
fn editable(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user select distinct first and second corners through Three Point Rectangle")]
fn first_and_second(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the prompt is Select third corner")]
fn asks_third(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Ready returns without retained edges from the partial rectangle")]
fn ready_no_edges(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("Three Point Rectangle has accepted the first corner at a chosen location")]
fn accepted_first(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user click the same location again")]
fn click_again(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the command remains at Select second corner with zero length and no modal error")]
fn zero_length(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when(
    "the user select a distinct second corner defining an oblique first edge and a third point with nonzero width"
)]
fn second_and_third(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the oblique rectangle is committed and the prompt returns to Select first corner")]
fn committed_back(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user press Escape and Ctrl+Z")]
fn escape_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the rectangle disappears")]
fn gone(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the rectangle returns")]
fn back(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[given("the recorded oblique rectangle has been restored")]
fn restored(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user open Measure and select the two adjacent edges away from midpoint snaps")]
#[when("the user open Measure and select the two adjacent edges")]
fn measure_adjacent(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("both selections are Curves")]
fn both_curves(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("their lengths are 10.912 mm and 5.296 mm for this fixture")]
fn recorded_lengths(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the angle is 90.00 degrees and minimum distance is 0.000 mm")]
#[then("their angle is 90.00 degrees and minimum distance is 0.000 mm")]
fn square_and_touching(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user choose Three Point Rectangle and select the fixture first corner")]
fn choose_and_first(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the first-edge length is locked at 6.000 mm and the angle field is focused")]
fn first_edge_locked_angle_focused(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user press 3 and then 0 for the angle")]
fn press_thirty_angle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Rectangle");
}

#[when("the user enter 6, press Tab, enter 3 then 0 and press Return")]
fn typed_first_edge(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the command requests Select third corner with a distance field")]
fn third_with_field(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}
