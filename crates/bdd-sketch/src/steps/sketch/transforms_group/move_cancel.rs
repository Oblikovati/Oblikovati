// SPDX-License-Identifier: GPL-2.0-only
//! Move steps that stop before a placement (move-10, move-11) (#4306, #4430).

use super::{
    move_setup::{self, PLAIN},
    ops, rotate_tool,
    shift_tool::{self, MOVE},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Move reopens with Optimize for Single Selection checked")]
fn reopen_move_with_single_selection(world: &mut BddWorld) {
    expect::panel_open(world, &[MOVE], true);
    rotate_tool::options_are(world, &[rotate_tool::OPTIMIZE], true);
}

#[given("Copy and Precise Input are unchecked")]
#[given("Move has Copy and Precise Input off")]
fn move_options_are_off(world: &mut BddWorld) {
    rotate_tool::options_are(world, &["Copy", rotate_tool::PRECISE], false);
}

#[when("the user selects the ellipse and clicks its center as base point")]
fn select_ellipse_and_base(world: &mut BddWorld) {
    move_setup::pick_ellipse(world);
    move_setup::pick_center(world);
}

#[then("the status requests an endpoint for Move")]
fn endpoint_prompt(world: &mut BddWorld) {
    shift_tool::asks_for_end(world, MOVE);
}

#[when("the user presses Escape before accepting an endpoint")]
#[when("the user presses Escape before choosing a base point")]
fn cancel_before_placement(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Move closes and the ellipse remains in its original position")]
fn original_ellipse_remains(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, MOVE);
}

#[when("the user enables Optimize for Single Selection and clicks the ellipse perimeter")]
fn select_one_ellipse(world: &mut BddWorld) {
    rotate_tool::set_option(world, rotate_tool::OPTIMIZE, PLAIN.single);
    move_setup::pick_ellipse(world);
}

/// The step before this one did not click the button, thus the stage came from the selection.
#[then("Base Point activates without a separate button click")]
fn single_selection_advances(world: &mut BddWorld) {
    shift_tool::asks_for_base(world, MOVE);
}

#[then("the status reads Select base point")]
fn request_base_point(world: &mut BddWorld) {
    expect::status(world, &["Select base point"]);
}
