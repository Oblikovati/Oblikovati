// SPDX-License-Identifier: GPL-2.0-only
//! Move refuses an end point that is the base point (move-12) (#4306, #4430).

use super::{
    move_setup::{self, PLAIN},
    rotate_state, rotate_tool,
    shift_tool::{self, MOVE},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the ellipse is selected with optimization on and Copy and Precise Input off")]
fn ellipse_selected(world: &mut BddWorld) {
    shift_tool::move_has(world, PLAIN);
    shift_tool::asks_for_base(world, MOVE);
}

#[when("the user chooses a canvas location as base point")]
fn choose_base(world: &mut BddWorld) {
    move_setup::pick_center(world);
}

#[when("the user chooses the same location again as endpoint")]
fn choose_same_endpoint(world: &mut BddWorld) {
    let base = rotate_state::picks(world).center;
    super::super::pick::click(world, super::super::pick::Target::At(base));
}

#[then("Move reports that the selected geometry could not be moved")]
fn reports_failure(world: &mut BddWorld) {
    expect::text_shown(world, &["The selected geometry could not be moved"]);
}

#[then("the message refers to Constraint Settings for Sketch Edit Tools")]
fn refers_to_constraint_settings(world: &mut BddWorld) {
    expect::text_shown(world, &["Constraint Settings for Sketch Edit Tools"]);
}

#[when("the user expands options")]
fn expand_options(world: &mut BddWorld) {
    rotate_tool::show_policies(world);
}

#[then("both constraint policies show Prompt")]
fn both_policies_prompt(world: &mut BddWorld) {
    for policy in [rotate_tool::DIMENSIONS, rotate_tool::RELATIONS] {
        expect::field_value(world, policy, "Prompt");
    }
}

#[then("the ellipse has no visible displacement")]
fn no_displacement(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}
