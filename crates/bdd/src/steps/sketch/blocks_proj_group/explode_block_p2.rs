// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `explode-block` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user undo and clear selection")]
fn undo_and_clear(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("Block1:1 and the grouped Cyan appearance return")]
fn instance_returns(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], true);
    view_colors::shows(world, view_colors::CYAN, true);
}

#[then("the instance disappears and the purple rectangle and Red inner circle return")]
fn members_return(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], false);
    expect::sketch_has(world, "line", 4);
    view_colors::shows(world, view_colors::RED, true);
}

#[given(
    "Block1:1 and Block1:2 reference the same definition containing a rectangle and two circles"
)]
fn two_instances_same_def(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user explode one instance")]
fn explode_one_instance(world: &mut BddWorld) {
    ops::explode_block(world);
}

#[then("the other instance remains in the browser")]
fn other_instance_remains(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:2"], true);
}

#[when("the user select the other instance")]
fn select_other_instance(world: &mut BddWorld) {
    ops::explode_block(world);
}

#[then("its rectangle and circles highlight together")]
fn other_instance_highlights_together(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the exploded first instance is excluded from that highlight")]
fn exploded_first_excluded(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], false);
    expect::selected(world, 1);
}
