// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-dwg-geometry` (#4306).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then("the options menu and toolbar close")]
fn then_options_menu_and_toolbar_close(_world: &mut BddWorld) {
    expect::not_implemented("the options menu and toolbar close");
}

#[then("the sketch returns to Ready without a visible projection")]
fn then_sketch_returns_ready_without_projection(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns to Ready without a visible projection");
}
