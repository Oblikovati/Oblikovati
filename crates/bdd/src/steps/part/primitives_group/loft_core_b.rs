// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `loft` (loft_core_b) Cucumber steps (#4305).

use super::loft_inputs::{self, ANGLE, START, SURFACE, TITLE, WEIGHT};
use crate::{steps::part::panel, world::BddWorld};
use cucumber::{given, then, when};

#[when("LoftSrf1 is reopened on the Conditions tab")]
#[when("the feature is reopened on Conditions")]
fn reopen_conditions(world: &mut BddWorld) {
    panel::reopen(world, SURFACE, TITLE);
}

#[then("the alternate condition and weight 2.000 ul are shown for Sketch1")]
fn weight_two_is_visible(world: &mut BddWorld) {
    panel::choice_is(world, START, "Angle");
    panel::field_holds(world, WEIGHT, "2");
}

#[given(
    "the user edits LoftSrf1, selects the alternate first-section condition, sets its weight to 2 and accepts"
)]
fn prepare_weight_two(world: &mut BddWorld) {
    loft_inputs::set_weight(world, "2");
}

#[given("LoftSrf1 has the alternate first-section condition and weight 2")]
fn prepare_pinned_weight_two(world: &mut BddWorld) {
    loft_inputs::create_surface(world);
    loft_inputs::set_weight(world, "2");
}

#[when("its first-section angle is changed from 90 to 45 degrees and OK is clicked")]
fn save_angle_45(world: &mut BddWorld) {
    world.part.last_area_cm2 = Some(loft_inputs::wall_area(world));
    panel::reopen(world, SURFACE, TITLE);
    panel::field_holds(world, ANGLE, "90 deg");
    panel::enter(world, ANGLE, "45 deg");
    loft_inputs::accept_surface(world);
}

#[then("the resulting surface is visibly reshaped")]
fn committed_surface_changes_radius(world: &mut BddWorld) {
    let before = world.part.last_area_cm2.expect("the wall before the edit");
    let after = loft_inputs::wall_area(world);
    // A change of 1 % of the wall is visible in the view.
    assert!(
        (after - before).abs() > 0.01 * before,
        "area of the wall: expected a visible change from {before} cm2, got {after} cm2"
    );
}

#[then("Sketch1 shows 45.00 degrees and weight 2.000 ul")]
fn saved_angle_and_weight_are_visible(world: &mut BddWorld) {
    panel::field_holds(world, ANGLE, "45 deg");
    panel::field_holds(world, WEIGHT, "2");
}
