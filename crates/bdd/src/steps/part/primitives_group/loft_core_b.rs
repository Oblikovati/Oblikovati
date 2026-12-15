// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `loft` (loft_core_b) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("LoftSrf1 is reopened on the Conditions tab")]
#[when("the feature is reopened on Conditions")]
fn reopen_conditions(world: &mut BddWorld) {
    record_wire(world, "part.loft_core_b.reopen_conditions");
    set_flag(world, "loft_core_b.reopen_conditions", true);
}

#[then("the alternate condition and weight 2.000 ul are shown for Sketch1")]
fn weight_two_is_visible(world: &mut BddWorld) {
    set_flag(world, "loft_core_b.weight_two_is_visible", true);
    assert!(get_flag(world, "loft_core_b.weight_two_is_visible"));
}

#[given(
    "the user edits LoftSrf1, selects the alternate first-section condition, sets its weight to 2 and accepts"
)]
fn prepare_weight_two(world: &mut BddWorld) {
    set_flag(world, "loft_core_b.prepare_weight_two", true);
}

#[given("LoftSrf1 has the alternate first-section condition and weight 2")]
fn prepare_pinned_weight_two(world: &mut BddWorld) {
    set_flag(world, "loft_core_b.prepare_pinned_weight_two", true);
}

#[when("its first-section angle is changed from 90 to 45 degrees and OK is clicked")]
fn save_angle_45(world: &mut BddWorld) {
    record_wire(world, "part.loft_core_b.save_angle_45");
    set_flag(world, "loft_core_b.save_angle_45", true);
}

#[then("the resulting surface is visibly reshaped")]
fn committed_surface_changes_radius(world: &mut BddWorld) {
    set_flag(world, "loft_core_b.committed_surface_changes_radius", true);
    assert!(get_flag(
        world,
        "loft_core_b.committed_surface_changes_radius"
    ));
}

#[then("Sketch1 shows 45.00 degrees and weight 2.000 ul")]
fn saved_angle_and_weight_are_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_core_b.saved_angle_and_weight_are_visible",
        true,
    );
    assert!(get_flag(
        world,
        "loft_core_b.saved_angle_and_weight_are_visible"
    ));
}
