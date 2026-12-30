// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `create-block` (#4306).

use super::{block_tool, ops};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::transforms_group::rotate_tool::set_option;
use crate::steps::sketch::{panel_checks, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens Create Block on the rectangle and separate circle")]
fn given_open_create_block_rect_circle(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
    expect::sketch_has(world, "circle", 1);
    block_tool::open(world);
}

#[when("the user select the four rectangle edges individually")]
fn when_select_four_edges(world: &mut BddWorld) {
    block_tool::pick_sides(world);
}

#[then("the blue selection accumulates and the separate circle is excluded")]
fn then_selection_accumulates_circle_excluded(world: &mut BddWorld) {
    expect::selected(world, 4);
    pick::target_has_selection_color(world, Target::CirclePerimeter, false);
}

#[when("the user select the rectangle corner at the sketch origin as the insertion point")]
fn when_select_origin_insertion_point(world: &mut BddWorld) {
    block_tool::pick_insert_point(world, [0.0; 2]);
}

#[when("the user check insertion-point Visibility and accept Block1")]
fn when_check_visibility_and_accept(world: &mut BddWorld) {
    set_option(world, "Visibility", true);
    block_tool::accept(world);
}

#[then("Blocks and Block1:1 appear in the browser")]
fn then_blocks_and_block1_1_appear(world: &mut BddWorld) {
    expect::browser_rows(world, &["Blocks", "Block1:1"], true);
}

#[then("the four selected rectangle edges remain in their original visible positions")]
fn then_four_edges_remain_visible(world: &mut BddWorld) {
    block_tool::has_start_lines(world, "Block1:1");
}

#[then("the separate circle is excluded")]
fn then_separate_circle_excluded(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[given("the sketch contains a rectangle and a separate circle")]
fn given_rect_and_circle(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
    expect::sketch_has(world, "circle", 1);
}

#[when("the user select the four rectangle edges in Create Block and accept")]
fn when_select_four_edges_and_accept(world: &mut BddWorld) {
    block_tool::create_from_sides(world);
}

#[then("a block instance appears and the separate circle remains outside its selection")]
fn then_block_appears_circle_outside(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], true);
    expect::sketch_has(world, "circle", 1);
}

#[when("the user open Create Block and cancel")]
fn when_open_create_block_and_cancel(world: &mut BddWorld) {
    block_tool::open(world);
    block_tool::cancel(world);
}

#[then("no block is added and existing geometry is retained")]
fn then_no_block_added_geometry_retained(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Block1", false);
    trace::is_unchanged(world);
}

#[given("the user creates and accepts a block from the four rectangle edges in this session")]
fn given_creates_block_in_session(world: &mut BddWorld) {
    block_tool::create_from_sides(world);
}

#[then("block browser entries disappear and return respectively")]
fn then_block_entries_disappear_and_return(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], true);
    ops::undo(world);
    expect::browser_rows(world, &["Block1:1"], false);
    ops::redo(world);
    expect::browser_rows(world, &["Block1:1"], true);
}

#[then("undo retains the original rectangle as ungrouped curves")]
fn then_undo_retains_ungrouped_curves(world: &mut BddWorld) {
    ops::undo(world);
    panel_checks::browser_has(world, "Block1", false);
    expect::sketch_has(world, "line", 4);
}

#[given("the sketch contains an isolated 206.514 mm horizontal line")]
fn given_isolated_line(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
    line_tool::is_long(world, 0, 206.514);
}

#[when("the user open Create Block and select the line")]
fn when_open_create_block_and_select_line(world: &mut BddWorld) {
    block_tool::open(world);
    pick::click(world, Target::Line);
}
