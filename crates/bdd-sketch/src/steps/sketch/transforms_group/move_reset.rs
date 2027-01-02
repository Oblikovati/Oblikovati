// SPDX-License-Identifier: GPL-2.0-only
//! Move steps that move the triad and set it back (move-14) (#4306, #4430).

use super::{
    move_setup, rotate_state,
    shift_precise::{self, DISTANCE_ANGLE},
    shift_tool,
};
use crate::steps::{expect, sketch::format_text_group::precise_tool};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// A place away from the ellipse and the origin, in centimeters.
const REMOTE: [f64; 2] = [0.5, -0.8];

#[given("the ellipse is selected in precise Base Point mode")]
fn select_precise_ellipse(world: &mut BddWorld) {
    shift_tool::move_has(world, move_setup::PRECISE);
    shift_precise::choose_mode(world, DISTANCE_ANGLE);
}

#[when("the user uses Reposition Triad to place the triad away from the sketch origin")]
fn reposition_triad(world: &mut BddWorld) {
    let center = shift_tool::center_of(world, "ellipse");
    shift_precise::reposition(world, center, REMOTE);
}

#[then("the triad is visible away from the sketch origin")]
fn triad_away_from_origin(world: &mut BddWorld) {
    shift_precise::triad_is_at(world, REMOTE);
}

#[when("the user clicks Reset to Origin")]
fn reset_triad(world: &mut BddWorld) {
    precise_tool::press(world, "Reset to Origin");
}

#[then("the visible triad moves to the sketch axes intersection")]
#[then("the visible triad is at the sketch axes intersection")]
#[then("the triad remains at the axes intersection")]
fn triad_at_origin(world: &mut BddWorld) {
    shift_precise::triad_is_at(world, [0.0; 2]);
}

#[then("the selected ellipse remains at its original position")]
#[then("the selected ellipse retains its recorded position")]
fn ellipse_unchanged(world: &mut BddWorld) {
    expect::selected(world, 1);
    rotate_state::is_at(world, 0);
}

#[then("the Distance and Angle fields appear blank")]
fn blank_fields(world: &mut BddWorld) {
    shift_precise::is_blank(world, DISTANCE_ANGLE);
}
