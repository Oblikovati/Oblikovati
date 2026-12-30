// SPDX-License-Identifier: GPL-2.0-only
//! Move with a copy, and Undo and Redo of an ellipse (move-07 to move-09) (#4306, #4430).

use super::{
    move_setup, ops, rotate_state, rotate_tool,
    shift_tool::{self, MOVE},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Move Copy has created the displaced ellipse and Move is closed")]
#[given("the precise ellipse Move has been accepted and Move closed")]
fn accepted_and_closed(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, MOVE);
}

#[when("the user enables Copy and selects the original ellipse")]
fn enable_copy_and_select(world: &mut BddWorld) {
    rotate_tool::set_option(world, "Copy", true);
    move_setup::pick_ellipse(world);
}

#[when("the user chooses its center as Base Point and clicks the displaced endpoint")]
fn copy_from_center(world: &mut BddWorld) {
    move_setup::pick_center(world);
    move_setup::pick_displaced_end(world);
}

#[then("a displaced ellipse and the original ellipse are both visible")]
fn copy_outlines(world: &mut BddWorld) {
    shift_tool::is_copied(world);
    expect::sketch_has(world, "ellipse", 2);
}

#[when("the user undoes")]
fn undo_move(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("the user redoes")]
fn redo_move(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the displaced ellipse returns")]
#[then("the ellipse returns to its displaced screen position")]
fn displaced_again(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}
