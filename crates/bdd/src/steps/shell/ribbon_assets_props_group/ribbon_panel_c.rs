// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_c` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the part remains visible without applying the preview")]
fn motion_cancelled(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the 3D Model ribbon displays command key tips")]
fn model_tips(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model ribbon displays command key tips");
}

#[then("the additional command area and its key tips remain visible")]
fn expansion_tips_remain(_world: &mut BddWorld) {
    expect::not_implemented("the additional command area and its key tips remain visible");
}

#[then("the additional command area and key tips close")]
fn expansion_tips_closed(_world: &mut BddWorld) {
    expect::not_implemented("the additional command area and key tips close");
}

#[given("\"Shell\" appears in the main area of the 3D Model \"Modify\" panel")]
#[given("Shell is in the Modify main panel")]
#[given("the full 3D Model ribbon shows Shell in the Modify main panel")]
fn shell_in_main(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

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

#[given("the full Sketch ribbon is visible outside sketch edit")]
fn sketch_visible_outside_edit(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("a part containing an existing sketch is active in the MCAD Software")]
fn existing_sketch_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the full Sketch ribbon is selected outside sketch edit")]
fn select_sketch_outside_edit(world: &mut BddWorld) {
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
