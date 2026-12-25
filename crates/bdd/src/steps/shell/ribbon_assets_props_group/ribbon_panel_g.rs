// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_g` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then};

#[given("a part containing an extrusion is active in the MCAD Software")]
fn extrusion_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("its geometry is highlighted in the viewport")]
fn browser_geometry_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("its geometry is highlighted in the viewport");
}

#[then("the area shows Move Bodies, Bend Part, and Copy Object")]
fn temporary_commands(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
