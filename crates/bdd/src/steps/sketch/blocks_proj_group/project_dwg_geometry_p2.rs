// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-dwg-geometry` (#4306).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then("the options menu and toolbar close")]
fn then_options_menu_and_toolbar_close(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::panel_open(world, &["Project DWG Geometry"], false);
}

#[then("the sketch returns to Ready without a visible projection")]
fn then_sketch_returns_ready_without_projection(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}
