// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_c` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, when};

#[given("a part is active in the MCAD Software outside sketch edit")]
fn active_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("a part contains an existing editable sketch")]
fn part_with_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("a part containing an existing sketch is active in the MCAD Software")]
fn existing_sketch_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the Create additional-command area")]
fn open_create(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[given("a part has an active editable sketch in the MCAD Software")]
#[given("a part contains an active editable sketch in the MCAD Software")]
fn active_editable_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
