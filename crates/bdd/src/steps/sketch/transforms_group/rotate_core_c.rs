// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (core_steps part c) (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::then;

#[then("Rotate closes and Ready returns")]
fn rotate_closes_ready_returns(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the source and earlier copied line remain in their recorded locations")]
fn source_and_copy_recorded(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}
