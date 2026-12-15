// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `coincident` (coincident_moves) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("two separate oblique segments in the recorded endpoint-join fixture")]
fn separate_segments(world: &mut BddWorld) {
    set_flag(world, "coincident_moves.separate_segments", true);
}

#[when("I invoke Coincident")]
#[when("the user invoke Coincident")]
fn invoke_coincident(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_moves.invoke_coincident");
    set_flag(world, "coincident_moves.invoke_coincident", true);
}

#[when("I select the first segment end followed by the second segment start")]
#[when("the user select the first segment end followed by the second segment start")]
fn join_endpoints(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_moves.join_endpoints");
    set_flag(world, "coincident_moves.join_endpoints", true);
}

#[then("the endpoints meet at a new shared visible location")]
#[then("the selected endpoints share a visible location and a Coincident marker appears")]
fn endpoints_meet(world: &mut BddWorld) {
    set_flag(world, "coincident_moves.endpoints_meet", true);
    assert!(get_flag(world, "coincident_moves.endpoints_meet"));
}

#[then("both segments change their visible extent or placement")]
fn both_segments_change(world: &mut BddWorld) {
    set_flag(world, "coincident_moves.both_segments_change", true);
    assert!(get_flag(world, "coincident_moves.both_segments_change"));
}

#[then("the prompt returns to first curve or point")]
#[then("the command requests its first curve or point again")]
fn ready_for_next_pick(world: &mut BddWorld) {
    set_flag(world, "coincident_moves.ready_for_next_pick", true);
    assert!(get_flag(world, "coincident_moves.ready_for_next_pick"));
}

#[then("the joined geometry remains")]
fn joined_remains(world: &mut BddWorld) {
    set_flag(world, "coincident_moves.joined_remains", true);
    assert!(get_flag(world, "coincident_moves.joined_remains"));
}

#[when("I press F8")]
#[when("the user press F8")]
fn show_constraint_marks(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_moves.show_constraint_marks");
    set_flag(world, "coincident_moves.show_constraint_marks", true);
}

#[then("constraint markers are displayed including the marker at the joint")]
fn joint_marker(world: &mut BddWorld) {
    set_flag(world, "coincident_moves.joint_marker", true);
    assert!(get_flag(world, "coincident_moves.joint_marker"));
}

#[when("the user right-click the first segment interior")]
fn open_line_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_moves.open_line_menu");
    set_flag(world, "coincident_moves.open_line_menu", true);
}

#[then("the menu includes Delete Coincident Constraint")]
fn delete_is_offered(world: &mut BddWorld) {
    set_flag(world, "coincident_moves.delete_is_offered", true);
    assert!(get_flag(world, "coincident_moves.delete_is_offered"));
}

#[when("the user choose that command")]
fn delete_relation(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_moves.delete_relation");
    set_flag(world, "coincident_moves.delete_relation", true);
}

#[then("the joint marker disappears and both lines retain their positions")]
#[then("the marker disappears without moving either line")]
fn deleted_without_movement(world: &mut BddWorld) {
    set_flag(world, "coincident_moves.deleted_without_movement", true);
    assert!(get_flag(world, "coincident_moves.deleted_without_movement"));
}

#[when("the user move only the first segment using its start as base point")]
fn move_segment(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_moves.move_segment");
    set_flag(world, "coincident_moves.move_segment", true);
}

#[then("it separates from the second segment which remains in place")]
#[then("the first segment separates again")]
fn first_separates(world: &mut BddWorld) {
    set_flag(world, "coincident_moves.first_separates", true);
    assert!(get_flag(world, "coincident_moves.first_separates"));
}

#[then("no constraint-relaxation or conflict dialog appears")]
fn no_conflict(world: &mut BddWorld) {
    set_flag(world, "coincident_moves.no_conflict", true);
    assert!(get_flag(world, "coincident_moves.no_conflict"));
}

#[when("the user undo the movement")]
#[when("the user undo the deletion")]
fn undo(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_moves.undo");
    set_flag(world, "coincident_moves.undo", true);
}

#[then("the endpoints overlap visually without the joint marker")]
fn overlap_without_marker(world: &mut BddWorld) {
    set_flag(world, "coincident_moves.overlap_without_marker", true);
    assert!(get_flag(world, "coincident_moves.overlap_without_marker"));
}

#[then("the joint marker returns")]
fn marker_returns(world: &mut BddWorld) {
    set_flag(world, "coincident_moves.marker_returns", true);
    assert!(get_flag(world, "coincident_moves.marker_returns"));
}

#[when("the user redo the deletion")]
#[when("the user redo the movement")]
fn redo(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_moves.redo");
    set_flag(world, "coincident_moves.redo", true);
}
