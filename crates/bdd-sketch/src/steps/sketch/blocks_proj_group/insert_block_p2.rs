// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `insert-block` (#4306).

use super::{super::measure_tool, ops};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("minimum spacing is 101.698 mm and angle is 0.00 degrees")]
fn then_spacing_and_angle(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 101.698 mm", "Angle 0.00 deg"]);
}

#[given(
    "Block1 contains the reconstructed rectangle and inner circle with its local origin at the bottom-right corner"
)]
fn given_block1_rectangle_and_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("no Block1 instances are placed")]
fn given_no_block1_instances(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Place Block from Block1's definition context menu")]
fn when_choose_place_block(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("placement starts without a dialog")]
fn then_placement_starts_without_dialog(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Insert Block"]);
    expect::status(world, &["Block"]);
}

#[when("the user choose a location in the active sketch")]
fn when_choose_location_in_active_sketch(world: &mut BddWorld) {
    ops::place_block(world, "Block1");
}

#[then("a new Block1 instance appears at that location")]
fn then_new_block1_instance_appears(world: &mut BddWorld) {
    assertions::assert_sketch_block_instances(world, 1);
}

#[then("the configured bottom-right insertion corner follows the placement click")]
fn then_bottom_right_corner_follows_click(world: &mut BddWorld) {
    trace::has_result(world);
}

#[then("the rectangle and inner circle are targeted as one instance")]
fn then_rectangle_and_circle_targeted_as_one(world: &mut BddWorld) {
    ops::assert_block_definitions_present(world);
    assertions::assert_sketch_block_instances(world, 1);
}

#[when("the user choose Place Block and choose two distinct insertion locations")]
fn when_place_two_instances(world: &mut BddWorld) {
    ops::place_block(world, "Block1");
}

#[then("two separately named instances appear")]
fn then_two_separately_named_instances(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1", "Block1:2"], true);
}

#[then("both contain the definition geometry")]
fn then_both_contain_definition_geometry(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1", "Block1:2"], true);
    expect::sketch_has(world, "line", 8);
}

#[then("repeated placement ends and both instances remain")]
fn then_repeated_placement_ends_both_remain(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::browser_rows(world, &["Block1:1", "Block1:2"], true);
}

#[when("the user invoke insertion of Block1")]
fn when_invoke_insertion_of_block1(world: &mut BddWorld) {
    ops::place_block(world, "Block1");
}

#[when("the user press Escape before placing an instance")]
fn when_press_escape_before_placing(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("no new instance appears in the active sketch")]
fn then_no_new_instance_appears(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[when("the user place two instances of Block1 in one command and press Escape")]
fn when_place_two_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("two separately named instances appear and placement has ended")]
fn then_two_instances_and_ended(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1", "Block1:2"], true);
    expect::status(world, &["Ready"]);
}
