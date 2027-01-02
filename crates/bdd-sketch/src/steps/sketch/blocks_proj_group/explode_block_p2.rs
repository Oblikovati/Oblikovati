// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `explode-block` (#4306): the window of the application does the
//! work, and the steps look at its result (#4430).

use super::{
    explode_block_p1::{explode_first, members_have_their_colors, outline},
    ops,
    placed_block::{self, Place, Shape},
};
use crate::{
    steps::{
        expect,
        shell::browser_tree::tree,
        sketch::{dimensions_group::line_tool, trace, view_colors::CYAN},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const INSTANCES: [Place; 2] = [[0.0, 0.0], [14.0, 0.0]];
/// `Block1` of the fixture with two blocks.
const BLOCK: Shape = Shape {
    corner: [0.0, 0.0],
    size: [10.0, 8.0],
    circles: &[([3.0, 4.0], 0.8), ([7.0, 4.0], 0.8)],
};

#[when("the user undo and clear selection")]
fn undo_and_clear(world: &mut BddWorld) {
    ops::undo(world);
    expect::browser_rows(world, &["Block1:1"], true);
    placed_block::clear_selection(world);
}

#[then("Block1:1 and the grouped Cyan appearance return")]
fn instance_returns(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], true);
    placed_block::places_show(world, &outline(), CYAN);
}

#[then("the instance disappears and the purple rectangle and Red inner circle return")]
fn members_return(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], false);
    members_have_their_colors(world);
}

#[given(
    "Block1:1 and Block1:2 reference the same definition containing a rectangle and two circles"
)]
fn two_instances_same_def(world: &mut BddWorld) {
    placed_block::are_at(world, &INSTANCES);
    expect::browser_rows(world, &["Block1:1", "Block1:2"], true);
}

#[when("the user explode one instance")]
fn explode_one_instance(world: &mut BddWorld) {
    explode_first(world);
    trace::has_new(world, "line", 4);
    trace::has_new(world, "circle", 2);
}

#[then("the other instance remains in the browser")]
fn other_instance_remains(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:2"], true);
    placed_block::are_at(world, &INSTANCES[1..]);
}

#[when("the user select the other instance")]
fn select_other_instance(world: &mut BddWorld) {
    tree::choose(world, "Block1:2");
}

#[then("its rectangle and circles highlight together")]
fn other_instance_highlights_together(world: &mut BddWorld) {
    placed_block::places_are_selected(world, &BLOCK.outline(INSTANCES[1]), true);
}

#[then("the exploded first instance is excluded from that highlight")]
fn exploded_first_excluded(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], false);
    assert_eq!(line_tool::ends(world, 0)[0], INSTANCES[0], "exploded line");
    placed_block::places_are_selected(world, &BLOCK.outline(INSTANCES[0]), false);
}
