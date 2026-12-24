// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `insert-block` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("minimum spacing is 101.698 mm and angle is 0.00 degrees")]
fn then_spacing_and_angle(_world: &mut BddWorld) {
    expect::not_implemented("minimum spacing is 101.698 mm and angle is 0.00 degrees");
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
    ops::place_block(world, "Block1");
}

#[then("placement starts without a dialog")]
fn then_placement_starts_without_dialog(_world: &mut BddWorld) {
    expect::not_implemented("placement starts without a dialog");
}

#[when("the user choose a location in the active sketch")]
fn when_choose_location_in_active_sketch(world: &mut BddWorld) {
    ops::place_block(world, "Block1");
}

#[then("a new Block1 instance appears at that location")]
fn then_new_block1_instance_appears(_world: &mut BddWorld) {
    expect::not_implemented("a new Block1 instance appears at that location");
}

#[then("the configured bottom-right insertion corner follows the placement click")]
fn then_bottom_right_corner_follows_click(_world: &mut BddWorld) {
    expect::not_implemented(
        "the configured bottom-right insertion corner follows the placement click",
    );
}

#[then("the rectangle and inner circle are targeted as one instance")]
fn then_rectangle_and_circle_targeted_as_one(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle and inner circle are targeted as one instance");
}

#[when("the user choose Place Block and choose two distinct insertion locations")]
fn when_place_two_instances(world: &mut BddWorld) {
    ops::place_block(world, "Block1");
}

#[then("two separately named instances appear")]
fn then_two_separately_named_instances(_world: &mut BddWorld) {
    expect::not_implemented("two separately named instances appear");
}

#[then("both contain the definition geometry")]
fn then_both_contain_definition_geometry(_world: &mut BddWorld) {
    expect::not_implemented("both contain the definition geometry");
}

#[then("repeated placement ends and both instances remain")]
fn then_repeated_placement_ends_both_remain(_world: &mut BddWorld) {
    expect::not_implemented("repeated placement ends and both instances remain");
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
fn then_no_new_instance_appears(_world: &mut BddWorld) {
    expect::not_implemented("no new instance appears in the active sketch");
}

#[when("the user place two instances of Block1 in one command and press Escape")]
fn when_place_two_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("two separately named instances appear and placement has ended")]
fn then_two_instances_and_ended(_world: &mut BddWorld) {
    expect::not_implemented("two separately named instances appear and placement has ended");
}
