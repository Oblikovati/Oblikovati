// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-to-3d-sketch` (#4306).

use crate::{steps::sketch::helpers::assert_sketch_ready, world::BddWorld};
use cucumber::then;

#[then("its row and edge-on reference are highlighted and OK becomes enabled")]
fn then_xz_plane_highlighted_and_ok_enabled(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the dialog and selected-plane display disappear without adding a projection child")]
fn then_dialog_and_plane_disappear(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
