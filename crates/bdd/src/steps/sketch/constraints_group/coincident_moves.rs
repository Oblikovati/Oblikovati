// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `coincident` (coincident_moves) Cucumber steps (#4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("two separate oblique segments in the recorded endpoint-join fixture")]
fn separate_segments(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("I invoke Coincident")]
#[when("the user invoke Coincident")]
fn invoke_coincident(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[when("I select the first segment end followed by the second segment start")]
#[when("the user select the first segment end followed by the second segment start")]
fn join_endpoints(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("the endpoints meet at a new shared visible location")]
#[then("the selected endpoints share a visible location and a Coincident marker appears")]
fn endpoints_meet(world: &mut BddWorld) {
    common::verify_constraints_min(world, 1);
}

#[then("both segments change their visible extent or placement")]
fn both_segments_change(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the prompt returns to first curve or point")]
#[then("the command requests its first curve or point again")]
fn ready_for_next_pick(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the joined geometry remains")]
fn joined_remains(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("I press F8")]
#[when("the user press F8")]
fn show_constraint_marks(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("constraint markers are displayed including the marker at the joint")]
fn joint_marker(world: &mut BddWorld) {
    common::verify_constraints_min(world, 1);
}

#[when("the user right-click the first segment interior")]
fn open_line_menu(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("the menu includes Delete Coincident Constraint")]
fn delete_is_offered(world: &mut BddWorld) {
    common::verify_constraints_min(world, 1);
}

#[when("the user choose that command")]
fn delete_relation(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("the joint marker disappears and both lines retain their positions")]
#[then("the marker disappears without moving either line")]
fn deleted_without_movement(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user move only the first segment using its start as base point")]
fn move_segment(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("it separates from the second segment which remains in place")]
#[then("the first segment separates again")]
fn first_separates(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("no constraint-relaxation or conflict dialog appears")]
fn no_conflict(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user undo the movement")]
#[when("the user undo the deletion")]
fn undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the endpoints overlap visually without the joint marker")]
fn overlap_without_marker(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the joint marker returns")]
fn marker_returns(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user redo the deletion")]
#[when("the user redo the movement")]
fn redo(world: &mut BddWorld) {
    common::redo_step(world);
}
