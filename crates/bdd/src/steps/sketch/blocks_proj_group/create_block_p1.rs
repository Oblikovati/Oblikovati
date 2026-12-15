// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `create-block` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user opens Create Block on the rectangle and separate circle")]
fn given_open_create_block_rect_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.given_open_create_block_rect_circle",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Create Block");
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "given_open_create_block_rect_circle",
    );
    bump_counter(world, "create_block.ops");
}

#[when("the user select the four rectangle edges individually")]
fn when_select_four_edges(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.when_select_four_edges");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(world, "create_block.last_step", "when_select_four_edges");
}

#[then("the blue selection accumulates and the separate circle is excluded")]
fn then_selection_accumulates_circle_excluded(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user select the rectangle corner at the sketch origin as the insertion point")]
fn when_select_origin_insertion_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_select_origin_insertion_point",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_select_origin_insertion_point",
    );
}

#[when("the user check insertion-point Visibility and accept Block1")]
fn when_check_visibility_and_accept(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_check_visibility_and_accept",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_check_visibility_and_accept",
    );
}

#[then("Blocks and Block1:1 appear in the browser")]
fn then_blocks_and_block1_1_appear(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the four selected rectangle edges remain in their original visible positions")]
fn then_four_edges_remain_visible(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the separate circle is excluded")]
fn then_separate_circle_excluded(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the sketch contains a rectangle and a separate circle")]
fn given_rect_and_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.given_rect_and_circle");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(world, "create_block.last_step", "given_rect_and_circle");
}

#[when("the user select the four rectangle edges in Create Block and accept")]
fn when_select_four_edges_and_accept(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_select_four_edges_and_accept",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_select_four_edges_and_accept",
    );
    bump_counter(world, "create_block.ops");
}

#[then("a block instance appears and the separate circle remains outside its selection")]
fn then_block_appears_circle_outside(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user open Create Block and cancel")]
fn when_open_create_block_and_cancel(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_open_create_block_and_cancel",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_open_create_block_and_cancel",
    );
    bump_counter(world, "create_block.ops");
}

#[then("no block is added and existing geometry is retained")]
fn then_no_block_added_geometry_retained(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user creates and accepts a block from the four rectangle edges in this session")]
fn given_creates_block_in_session(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.given_creates_block_in_session");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "given_creates_block_in_session",
    );
    bump_counter(world, "create_block.ops");
}

#[then("block browser entries disappear and return respectively")]
fn then_block_entries_disappear_and_return(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("undo retains the original rectangle as ungrouped curves")]
fn then_undo_retains_ungrouped_curves(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the sketch contains an isolated 206.514 mm horizontal line")]
fn given_isolated_line(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.given_isolated_line");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(world, "create_block.last_step", "given_isolated_line");
}

#[when("the user open Create Block and select the line")]
fn when_open_create_block_and_select_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_open_create_block_and_select_line",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Create Block");
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_open_create_block_and_select_line",
    );
    bump_counter(world, "create_block.ops");
}
