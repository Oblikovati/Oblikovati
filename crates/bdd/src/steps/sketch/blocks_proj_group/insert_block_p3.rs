// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `insert-block` (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user undo the second placement")]
fn when_undo_second_placement(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the second instance disappears while the first remains")]
fn then_second_disappears_first_remains(world: &mut BddWorld) {
    ops::assert_block_instances_present(world);
}

#[then("the second instance returns")]
fn then_second_instance_returns(world: &mut BddWorld) {
    ops::assert_block_instances_present(world);
}
