// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (core_steps part c) (#4306).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then("Rotate closes and Ready returns")]
fn rotate_closes_ready_returns(world: &mut BddWorld) {
    expect::panel_open(world, &["Rotate"], false);
    expect::status(world, &["Ready"]);
}

#[then("the source and earlier copied line remain in their recorded locations")]
fn source_and_copy_recorded(_world: &mut BddWorld) {
    expect::not_implemented(
        "the source and earlier copied line remain in their recorded locations",
    );
}
