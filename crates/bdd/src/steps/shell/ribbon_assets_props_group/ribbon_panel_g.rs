// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_g` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the Modify additional command area is pinned and remains open after a click in empty viewport space"
)]
fn pinned_before_home(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("a part containing an extrusion is active in the MCAD Software")]
fn extrusion_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the full 3D Model ribbon has the Modify additional-command area open and unpinned")]
fn browser_unpinned(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the full 3D Model ribbon has the Modify additional-command area open and pinned")]
fn browser_pinned(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the extrusion in the model browser")]
fn select_browser_extrusion(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the extrusion is selected in the browser")]
fn browser_extrusion_selected(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion is selected in the browser");
}

#[then("its geometry is highlighted in the viewport")]
fn browser_geometry_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("its geometry is highlighted in the viewport");
}

#[then("the area shows Move Bodies, Bend Part, and Copy Object")]
fn temporary_commands(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
