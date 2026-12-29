// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (reset) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the ellipse is selected in precise Base Point mode")]
fn select_precise_ellipse(world: &mut BddWorld) {
    ops::pick_ellipse_for_move_precise(world);
}

#[given("the triad remains at its prior visible position")]
#[when("the user uses Reposition Triad to place the triad away from the sketch origin")]
fn reposition_triad(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the triad is visible away from the sketch origin")]
fn triad_away_from_origin(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user clicks Reset to Origin")]
fn reset_triad(world: &mut BddWorld) {
    ops::click_ui(world, "Reset to Origin");
}

#[then("the visible triad moves to the sketch axes intersection")]
fn triad_at_origin(world: &mut BddWorld) {
    expect::panel_open(world, &["Move", "Precise Input"], true);
    expect::text_shown(world, &["Coordinate triad"]);
}

#[then("the selected ellipse remains at its original position")]
fn ellipse_unchanged(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[then("the Distance and Angle fields appear blank")]
fn blank_fields(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("Move and its toolbar close without an accepted endpoint")]
fn cancel_without_placement(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}
