// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `create-block` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens Create Block on the rectangle and separate circle")]
fn given_open_create_block_rect_circle(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CreateBlock");
}

#[when("the user select the four rectangle edges individually")]
fn when_select_four_edges(world: &mut BddWorld) {
    ops::create_block(world, "Block1");
}

#[then("the blue selection accumulates and the separate circle is excluded")]
fn then_selection_accumulates_circle_excluded(_world: &mut BddWorld) {
    expect::not_implemented("the blue selection accumulates and the separate circle is excluded");
}

#[when("the user select the rectangle corner at the sketch origin as the insertion point")]
fn when_select_origin_insertion_point(world: &mut BddWorld) {
    ops::create_block(world, "Block1");
}

#[when("the user check insertion-point Visibility and accept Block1")]
fn when_check_visibility_and_accept(world: &mut BddWorld) {
    ops::create_block(world, "Block1");
}

#[then("Blocks and Block1:1 appear in the browser")]
fn then_blocks_and_block1_1_appear(world: &mut BddWorld) {
    expect::browser_rows(world, &["Blocks", "Block1:1"], true);
}

#[then("the four selected rectangle edges remain in their original visible positions")]
fn then_four_edges_remain_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "the four selected rectangle edges remain in their original visible positions",
    );
}

#[then("the separate circle is excluded")]
fn then_separate_circle_excluded(_world: &mut BddWorld) {
    expect::not_implemented("the separate circle is excluded");
}

#[given("the sketch contains a rectangle and a separate circle")]
fn given_rect_and_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select the four rectangle edges in Create Block and accept")]
fn when_select_four_edges_and_accept(world: &mut BddWorld) {
    ops::create_block(world, "Block1");
}

#[then("a block instance appears and the separate circle remains outside its selection")]
fn then_block_appears_circle_outside(_world: &mut BddWorld) {
    expect::not_implemented(
        "a block instance appears and the separate circle remains outside its selection",
    );
}

#[when("the user open Create Block and cancel")]
fn when_open_create_block_and_cancel(world: &mut BddWorld) {
    ops::create_block(world, "Block1");
}

#[then("no block is added and existing geometry is retained")]
fn then_no_block_added_geometry_retained(_world: &mut BddWorld) {
    expect::not_implemented("no block is added and existing geometry is retained");
}

#[given("the user creates and accepts a block from the four rectangle edges in this session")]
fn given_creates_block_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("block browser entries disappear and return respectively")]
fn then_block_entries_disappear_and_return(_world: &mut BddWorld) {
    expect::not_implemented("block browser entries disappear and return respectively");
}

#[then("undo retains the original rectangle as ungrouped curves")]
fn then_undo_retains_ungrouped_curves(_world: &mut BddWorld) {
    expect::not_implemented("undo retains the original rectangle as ungrouped curves");
}

#[given("the sketch contains an isolated 206.514 mm horizontal line")]
fn given_isolated_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Create Block and select the line")]
fn when_open_create_block_and_select_line(world: &mut BddWorld) {
    ops::create_block(world, "Block1");
}
