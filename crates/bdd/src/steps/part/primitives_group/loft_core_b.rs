// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `loft` (loft_core_b) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{click_part_widget, ensure_live_solid_box},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("LoftSrf1 is reopened on the Conditions tab")]
#[when("the feature is reopened on Conditions")]
fn reopen_conditions(world: &mut BddWorld) {
    click_part_widget(world, "Loft");
}

#[then("the alternate condition and weight 2.000 ul are shown for Sketch1")]
fn weight_two_is_visible(_world: &mut BddWorld) {
    expect::not_implemented("the alternate condition and weight 2.000 ul are shown for Sketch1");
}

#[given(
    "the user edits LoftSrf1, selects the alternate first-section condition, sets its weight to 2 and accepts"
)]
fn prepare_weight_two(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("LoftSrf1 has the alternate first-section condition and weight 2")]
fn prepare_pinned_weight_two(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("its first-section angle is changed from 90 to 45 degrees and OK is clicked")]
fn save_angle_45(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}

#[then("the resulting surface is visibly reshaped")]
fn committed_surface_changes_radius(_world: &mut BddWorld) {
    expect::not_implemented("the resulting surface is visibly reshaped");
}

#[then("Sketch1 shows 45.00 degrees and weight 2.000 ul")]
fn saved_angle_and_weight_are_visible(_world: &mut BddWorld) {
    expect::not_implemented("Sketch1 shows 45.00 degrees and weight 2.000 ul");
}
