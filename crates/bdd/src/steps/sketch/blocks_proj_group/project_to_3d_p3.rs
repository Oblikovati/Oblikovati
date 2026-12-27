// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-to-3d-sketch` (#4306).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then("its row and edge-on reference are highlighted and OK becomes enabled")]
fn then_xz_plane_highlighted_and_ok_enabled(_world: &mut BddWorld) {
    expect::not_implemented("its row and edge-on reference are highlighted and OK becomes enabled");
}

#[then("the dialog and selected-plane display disappear without adding a projection child")]
fn then_dialog_and_plane_disappear(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dialog and selected-plane display disappear without adding a projection child",
    );
}
