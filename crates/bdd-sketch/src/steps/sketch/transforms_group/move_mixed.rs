// SPDX-License-Identifier: GPL-2.0-only
//! Move with one coordinate and an angle (move-19, move-20) (#4306, #4430).

use super::{
    move_setup, ops, rotate_state,
    shift_precise::{self, X_ANGLE, Y_ANGLE},
    shift_tool::{self, MOVE},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Move has Copy off and Precise Input and Optimize for Single Selection on")]
#[given("Move reopens with Precise Input and single-selection optimization on and Copy off")]
fn precise_options(world: &mut BddWorld) {
    shift_tool::move_has(world, move_setup::PRECISE);
}

#[given("the ellipse is selected with X coordinate and X axis angle mode")]
fn x_angle_selected(world: &mut BddWorld) {
    shift_tool::asks_for_base(world, MOVE);
    expect::field_value(world, "Coordinate mode", X_ANGLE);
}

#[when("its recorded center is chosen as the base point")]
fn choose_center(world: &mut BddWorld) {
    move_setup::pick_center(world);
}

/// The scenario with Y and an angle selects the ellipse with this step.
#[when("the ellipse center is chosen as the base point")]
fn select_and_choose_center(world: &mut BddWorld) {
    move_setup::pick_ellipse(world);
    move_setup::pick_center(world);
}

#[when("individual keys enter X=10 and Angle=45")]
fn enter_x_angle(world: &mut BddWorld) {
    shift_precise::type_pair(world, X_ANGLE, ["10", "45"]);
    shift_tool::typed(world, [1.0, 1.0]);
}

#[when("individual keys replace Y with 5 and Angle with 45")]
fn enter_y_angle(world: &mut BddWorld) {
    shift_precise::type_pair(world, Y_ANGLE, ["5", "45"]);
    shift_tool::typed(world, [0.5, 0.5]);
}

#[when("Return is pressed")]
fn press_return(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("Move returns to geometry selection without an error or question")]
#[then("Move returns to geometry selection without a question or error")]
#[then("Move returns to geometry selection without an error or relaxation question")]
#[then("Move returns to geometry selection without another warning")]
#[then("Move returns to geometry selection without an error dialog")]
#[then("Move returns to geometry selection")]
#[then("the placement accepts without a question or error")]
fn asks_for_geometry(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, MOVE);
}

#[then("one ellipse remains at the up-left position")]
fn check_displacement(world: &mut BddWorld) {
    shift_tool::is_moved(world);
    let [right, up] = shift_tool::shift_on_screen(world);
    assert!(
        right < 0.0 && up > 0.0,
        "Move: expected it above and left, got {right} mm right and {up} mm up"
    );
}

#[when("Done and undoes are used")]
fn finish_and_undo(world: &mut BddWorld) {
    shift_tool::finish(world);
    ops::undo(world);
}

#[then("the ellipse returns to its original visible position")]
#[then("the original visible ellipse position is restored")]
#[then("the ellipse returns to its original position")]
#[then("the ellipse returns to its original screen position")]
#[then("the original fixture position is restored again")]
#[then("only the original ellipse remains in the pair")]
#[then("the trial copy is removed again")]
fn original_restored(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[given("reopening Move retains the previously selected mixed X/angle mode")]
fn reopen_x_angle(world: &mut BddWorld) {
    expect::field_value(world, "Coordinate mode", X_ANGLE);
}

#[when("Y coordinate and X axis angle is selected")]
fn select_y_angle(world: &mut BddWorld) {
    shift_precise::choose_mode(world, Y_ANGLE);
}
