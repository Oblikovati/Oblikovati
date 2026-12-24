// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (reset) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the ellipse is selected in precise Base Point mode")]
fn select_precise_ellipse(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the triad remains at its prior visible position")]
#[when("the user uses Reposition Triad to place the triad away from the sketch origin")]
fn reposition_triad(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the triad is visible away from the sketch origin")]
fn triad_away_from_origin(_world: &mut BddWorld) {
    expect::not_implemented("the triad is visible away from the sketch origin");
}

#[when("the user clicks Reset to Origin")]
fn reset_triad(world: &mut BddWorld) {
    ops::click_ui(world, "Reset");
}

#[then("the visible triad moves to the sketch axes intersection")]
fn triad_at_origin(_world: &mut BddWorld) {
    expect::not_implemented("the visible triad moves to the sketch axes intersection");
}

#[then("the selected ellipse remains at its original position")]
fn ellipse_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the selected ellipse remains at its original position");
}

#[then("the Distance and Angle fields appear blank")]
fn blank_fields(_world: &mut BddWorld) {
    expect::not_implemented("the Distance and Angle fields appear blank");
}

#[then("Move and its toolbar close without an accepted endpoint")]
fn cancel_without_placement(_world: &mut BddWorld) {
    expect::not_implemented("Move and its toolbar close without an accepted endpoint");
}
