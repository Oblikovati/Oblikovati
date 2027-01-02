// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-to-3d-sketch` (#4306).

use crate::steps::expect;
use crate::steps::sketch::panel_checks;
use crate::world::BddWorld;
use cucumber::then;

#[then("its row and edge-on reference are highlighted and OK becomes enabled")]
fn then_xz_plane_highlighted_and_ok_enabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["XZ Plane"], true);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("the dialog and selected-plane display disappear without adding a projection child")]
fn then_dialog_and_plane_disappear(world: &mut BddWorld) {
    expect::panel_open(world, &["Project to 3D Sketch"], false);
    expect::widget_checked(world, &["XZ Plane"], false);
    panel_checks::browser_has(world, "Project from Sketch3", false);
}
