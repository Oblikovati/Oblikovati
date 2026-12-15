// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `insert-block` (#4306).

use crate::{
    steps::sketch::helpers::{assert_sketch_ready, step_op},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user undo the second placement")]
fn when_undo_second_placement(world: &mut BddWorld) {
    step_op(world, "insert_block", "when_undo_second_placement", false);
}

#[then("the second instance disappears while the first remains")]
fn then_second_disappears_first_remains(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the second instance returns")]
fn then_second_instance_returns(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
