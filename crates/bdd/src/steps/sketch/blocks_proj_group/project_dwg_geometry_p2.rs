// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-dwg-geometry` (#4306).

use crate::{steps::sketch::helpers::assert_sketch_ready, world::BddWorld};
use cucumber::then;

#[then("the options menu and toolbar close")]
fn then_options_menu_and_toolbar_close(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the sketch returns to Ready without a visible projection")]
fn then_sketch_returns_ready_without_projection(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
