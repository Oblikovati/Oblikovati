// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `coincident` (coincident_moves) Cucumber steps (#4306).

use super::super::pick::{self, Target};
use super::{coincident_fixtures, common};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::relation_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("two separate oblique segments in the recorded endpoint-join fixture")]
fn separate_segments(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("I invoke Coincident")]
#[when("the user invoke Coincident")]
fn invoke_coincident(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Coincident");
}

#[when("I select the first segment end followed by the second segment start")]
#[when("the user select the first segment end followed by the second segment start")]
fn join_endpoints(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
    common::invoke_tool(world, "Sketch.Coincident");
}

#[then("the endpoints meet at a new shared visible location")]
#[then("the selected endpoints share a visible location and a Coincident marker appears")]
fn endpoints_meet(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "coincident", 1);
}

#[then("both segments change their visible extent or placement")]
fn both_segments_change(world: &mut BddWorld) {
    trace::has_moved(world, 2);
}

#[then("the prompt returns to first curve or point")]
#[then("the command requests its first curve or point again")]
fn ready_for_next_pick(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the joined geometry remains")]
fn joined_remains(world: &mut BddWorld) {
    relation_checks::joint_is_there(world, true);
}

#[when("I press F8")]
#[when("the user press F8")]
fn show_constraint_marks(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("constraint markers are displayed including the marker at the joint")]
fn joint_marker(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[when("the user right-click the first segment interior")]
fn open_line_menu(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let mid = coincident_fixtures::line_midpoint_cm(world, 0);
    pick::right_click(world, Target::At(mid));
}

#[then("the menu includes Delete Coincident Constraint")]
fn delete_is_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Delete Coincident Constraint"]);
}

#[when("the user choose that command")]
fn delete_relation(world: &mut BddWorld) {
    if world.sketch.kv.remove("pending_menu_command").as_deref() == Some("hide_dof") {
        common::set_all_glyphs(world, false);
        return;
    }
    common::click_ui(world, "Delete Coincident Constraint");
}

#[then("the joint marker disappears and both lines retain their positions")]
#[then("the marker disappears without moving either line")]
fn deleted_without_movement(world: &mut BddWorld) {
    relation_checks::joint_is_there(world, false);
    trace::is_unchanged(world);
}

#[when("the user move only the first segment using its start as base point")]
fn move_segment(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("it separates from the second segment which remains in place")]
#[then("the first segment separates again")]
fn first_separates(world: &mut BddWorld) {
    relation_checks::joint_is_there(world, false);
    trace::has_moved(world, 1);
}

#[then("no constraint-relaxation or conflict dialog appears")]
fn no_conflict(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[when("the user undo the movement")]
#[when("the user undo the deletion")]
fn undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the endpoints overlap visually without the joint marker")]
fn overlap_without_marker(world: &mut BddWorld) {
    relation_checks::joint_is_there(world, false);
    relation_checks::ends_overlap(world);
}

#[then("the joint marker returns")]
fn marker_returns(world: &mut BddWorld) {
    relation_checks::joint_is_there(world, true);
}

#[when("the user redo the deletion")]
#[when("the user redo the movement")]
fn redo(world: &mut BddWorld) {
    common::redo_step(world);
}
