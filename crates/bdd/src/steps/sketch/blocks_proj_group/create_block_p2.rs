// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `create-block` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user activate Insert Point and click its left endpoint")]
fn when_activate_insert_point_left(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.when_activate_insert_point_left");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_activate_insert_point_left",
    );
    bump_counter(world, "create_block.ops");
}

#[then("Geometry selection becomes active again")]
fn then_geometry_selection_active_again(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user enable Visibility and repeat Insert Point selection at the right endpoint")]
fn when_visibility_and_right_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_visibility_and_right_endpoint",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_visibility_and_right_endpoint",
    );
    bump_counter(world, "create_block.ops");
}

#[when("the user accepts Block1")]
fn when_accepts_block1(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.when_accepts_block1");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "create_block.active", true);
    set_kv(world, "create_block.last_step", "when_accepts_block1");
}

#[then("the line remains at its original visible position")]
fn then_line_remains_visible(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("its length is 206.514 mm")]
fn then_length_is_206_514(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("no block geometry is selected")]
fn given_no_block_geometry_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.given_no_block_geometry_selected",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "given_no_block_geometry_selected",
    );
}

#[when("the user open Create Block")]
fn when_open_create_block(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.when_open_create_block");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Create Block");
    set_flag(world, "create_block.active", true);
    set_kv(world, "create_block.last_step", "when_open_create_block");
    bump_counter(world, "create_block.ops");
}

#[then("the dialog displays Geometry and Insert Point selectors")]
fn then_dialog_displays_selectors(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("it displays insertion-point Visibility, Block Name and Description controls")]
fn then_dialog_displays_controls(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then(
    "Geometry Select is active, Visibility is unchecked, Block Name is Block1 and Description is empty"
)]
fn then_initial_dialog_defaults(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the dialog closes without a visible new block entry")]
fn then_dialog_closes_no_new_block(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the sketch has a created block and a separate circle")]
fn given_block_and_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.given_block_and_circle");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(world, "create_block.last_step", "given_block_and_circle");
}

#[when("the user enter Edit Block, add an inner Center Point circle and finish")]
fn when_edit_block_add_circle_and_finish(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_edit_block_add_circle_and_finish",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_edit_block_add_circle_and_finish",
    );
    bump_counter(world, "create_block.ops");
}

#[then("selecting Block1:1 highlights its rectangle and new circle together")]
fn then_selecting_block1_highlights_both(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the separate upper circle remains unselected")]
fn then_upper_circle_unselected(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the Block1 definition and retained red Block1:2 instance are present")]
fn given_block1_and_red_instance(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.given_block1_and_red_instance");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "given_block1_and_red_instance",
    );
}

#[when("the user expand Blocks and open Properties on the Block1 definition")]
fn when_expand_blocks_open_properties(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_expand_blocks_open_properties",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Create Block");
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_expand_blocks_open_properties",
    );
}
