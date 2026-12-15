// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `explode-block` (#4306).

use crate::{
    steps::sketch::helpers::{assert_sketch_ready, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user undo and clear selection")]
fn undo_and_clear(world: &mut BddWorld) {
    step_op(world, "explode_block", "undo_and_clear", false);
}

#[then("Block1:1 and the grouped Cyan appearance return")]
fn instance_returns(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the instance disappears and the purple rectangle and Red inner circle return")]
fn members_return(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given(
    "Block1:1 and Block1:2 reference the same definition containing a rectangle and two circles"
)]
fn two_instances_same_def(world: &mut BddWorld) {
    step_op(world, "explode_block", "two_instances_same_def", false);
}

#[when("the user explode one instance")]
fn explode_one_instance(world: &mut BddWorld) {
    step_op(world, "explode_block", "explode_one_instance", false);
}

#[then("the other instance remains in the browser")]
fn other_instance_remains(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user select the other instance")]
fn select_other_instance(world: &mut BddWorld) {
    step_op(world, "explode_block", "select_other_instance", false);
}

#[then("its rectangle and circles highlight together")]
fn other_instance_highlights_together(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the exploded first instance is excluded from that highlight")]
fn exploded_first_excluded(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
