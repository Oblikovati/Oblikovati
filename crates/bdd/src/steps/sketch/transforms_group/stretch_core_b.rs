// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (core_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{record_wire, set_flag},
    world::BddWorld,
};
use cucumber::when;

#[when(
    "the user clicks empty canvas above and right of that endpoint, then clicks the opposite empty-canvas corner"
)]
fn click_empty_corners(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_core_b.click_empty_corners");
    set_flag(world, "tf.stretch_core_b.click_empty_corners", true);
}
