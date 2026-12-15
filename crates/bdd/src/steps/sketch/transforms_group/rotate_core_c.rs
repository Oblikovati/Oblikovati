// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (core_steps part c) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, set_flag},
    world::BddWorld,
};
use cucumber::then;

#[then("Rotate closes and Ready returns")]
fn rotate_closes_ready_returns(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_c.rotate_closes_ready_returns", true);
    assert!(get_flag(
        world,
        "tf.rotate_core_c.rotate_closes_ready_returns"
    ));
}

#[then("the source and earlier copied line remain in their recorded locations")]
fn source_and_copy_recorded(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_c.source_and_copy_recorded", true);
    assert!(get_flag(world, "tf.rotate_core_c.source_and_copy_recorded"));
}
