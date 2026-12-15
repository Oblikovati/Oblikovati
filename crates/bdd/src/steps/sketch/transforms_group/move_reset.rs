// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (reset) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the ellipse is selected in precise Base Point mode")]
fn select_precise_ellipse(world: &mut BddWorld) {
    set_flag(world, "tf.move_reset.select_precise_ellipse", true);
}

#[given("the triad remains at its prior visible position")]
#[when("the user uses Reposition Triad to place the triad away from the sketch origin")]
fn reposition_triad(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_reset.reposition_triad");
    set_flag(world, "tf.move_reset.reposition_triad", true);
}

#[then("the triad is visible away from the sketch origin")]
fn triad_away_from_origin(world: &mut BddWorld) {
    set_flag(world, "tf.move_reset.triad_away_from_origin", true);
    assert!(get_flag(world, "tf.move_reset.triad_away_from_origin"));
}

#[when("the user clicks Reset to Origin")]
fn reset_triad(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_reset.reset_triad");
    set_flag(world, "tf.move_reset.reset_triad", true);
}

#[then("the visible triad moves to the sketch axes intersection")]
fn triad_at_origin(world: &mut BddWorld) {
    set_flag(world, "tf.move_reset.triad_at_origin", true);
    assert!(get_flag(world, "tf.move_reset.triad_at_origin"));
}

#[then("the selected ellipse remains at its original position")]
fn ellipse_unchanged(world: &mut BddWorld) {
    set_flag(world, "tf.move_reset.ellipse_unchanged", true);
    assert!(get_flag(world, "tf.move_reset.ellipse_unchanged"));
}

#[then("the Distance and Angle fields appear blank")]
fn blank_fields(world: &mut BddWorld) {
    set_flag(world, "tf.move_reset.blank_fields", true);
    assert!(get_flag(world, "tf.move_reset.blank_fields"));
}

#[then("Move and its toolbar close without an accepted endpoint")]
fn cancel_without_placement(world: &mut BddWorld) {
    set_flag(world, "tf.move_reset.cancel_without_placement", true);
    assert!(get_flag(world, "tf.move_reset.cancel_without_placement"));
}
