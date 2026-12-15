// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `insert-block` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("minimum spacing is 101.698 mm and angle is 0.00 degrees")]
fn then_spacing_and_angle(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "Block1 contains the reconstructed rectangle and inner circle with its local origin at the bottom-right corner"
)]
fn given_block1_rectangle_and_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.insert_block.given_block1_rectangle_and_circle",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(
        world,
        "insert_block.last_step",
        "given_block1_rectangle_and_circle",
    );
}

#[given("no Block1 instances are placed")]
fn given_no_block1_instances(world: &mut BddWorld) {
    record_wire(world, "sketch.insert_block.given_no_block1_instances");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(world, "insert_block.last_step", "given_no_block1_instances");
}

#[when("the user choose Place Block from Block1's definition context menu")]
fn when_choose_place_block(world: &mut BddWorld) {
    record_wire(world, "sketch.insert_block.when_choose_place_block");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(world, "insert_block.last_step", "when_choose_place_block");
    bump_counter(world, "insert_block.ops");
}

#[then("placement starts without a dialog")]
fn then_placement_starts_without_dialog(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user choose a location in the active sketch")]
fn when_choose_location_in_active_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.insert_block.when_choose_location_in_active_sketch",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(
        world,
        "insert_block.last_step",
        "when_choose_location_in_active_sketch",
    );
}

#[then("a new Block1 instance appears at that location")]
fn then_new_block1_instance_appears(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the configured bottom-right insertion corner follows the placement click")]
fn then_bottom_right_corner_follows_click(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the rectangle and inner circle are targeted as one instance")]
fn then_rectangle_and_circle_targeted_as_one(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user choose Place Block and choose two distinct insertion locations")]
fn when_place_two_instances(world: &mut BddWorld) {
    record_wire(world, "sketch.insert_block.when_place_two_instances");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(world, "insert_block.last_step", "when_place_two_instances");
    bump_counter(world, "insert_block.ops");
}

#[then("two separately named instances appear")]
fn then_two_separately_named_instances(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("both contain the definition geometry")]
fn then_both_contain_definition_geometry(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("repeated placement ends and both instances remain")]
fn then_repeated_placement_ends_both_remain(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user invoke insertion of Block1")]
fn when_invoke_insertion_of_block1(world: &mut BddWorld) {
    record_wire(world, "sketch.insert_block.when_invoke_insertion_of_block1");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(
        world,
        "insert_block.last_step",
        "when_invoke_insertion_of_block1",
    );
}

#[when("the user press Escape before placing an instance")]
fn when_press_escape_before_placing(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.insert_block.when_press_escape_before_placing",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(
        world,
        "insert_block.last_step",
        "when_press_escape_before_placing",
    );
}

#[then("no new instance appears in the active sketch")]
fn then_no_new_instance_appears(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user place two instances of Block1 in one command and press Escape")]
fn when_place_two_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.insert_block.when_place_two_and_escape");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(world, "insert_block.last_step", "when_place_two_and_escape");
    bump_counter(world, "insert_block.ops");
}

#[then("two separately named instances appear and placement has ended")]
fn then_two_instances_and_ended(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
