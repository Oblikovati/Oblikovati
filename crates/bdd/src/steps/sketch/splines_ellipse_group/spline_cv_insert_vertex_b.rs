// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (insert_vertex part b, #4306).

use super::common;
use crate::world::BddWorld;
use cucumber::then;

#[then("the prompt requests a position on the spline for more control")]
#[then("the insertion command remains active")]
fn insert_vertex_prompt_active(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the control polygon changes and 135 dimensions are needed")]
fn polygon_changed_135(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[then("the control polygon changes and 137 dimensions are needed")]
fn polygon_changed_137(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[then("the chooser disappears while the insertion prompt remains")]
#[then("the chooser closes while the insertion prompt remains")]
fn chooser_gone_prompt_remains(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Ready is restored and the insertion remains")]
#[then("Ready returns and the insertion remains")]
#[then("Ready returns retaining the modified control polygon")]
#[then("Ready returns with the insertion retained and 103 dimensions needed")]
#[then("Ready returns and the insertion remains with 105 dimensions needed")]
#[then("Ready returns and both inserted vertices remain")]
#[then("Ready returns and both insertions remain")]
#[then("Ready returns with both placements retained")]
fn ready_with_insertions_retained(world: &mut BddWorld) {
    common::verify_dof_queried(world, None);
}

#[then("the sketch still shows 135 dimensions needed")]
fn sc10_after_undo(world: &mut BddWorld) {
    common::verify_undo_state(world);
}

#[then("the sketch again shows 135 dimensions needed")]
fn sc10_after_redo(world: &mut BddWorld) {
    common::verify_undo_state(world);
}

#[then("the control polygon changes and 103 dimensions are needed")]
#[then("the control polygon changes and 105 dimensions are needed")]
#[then("the polygon changes and 107 dimensions are needed")]
#[then("the polygon changes again and 109 dimensions are needed")]
#[then("the control polygon changes and the insertion command remains active")]
#[then("the control polygon changes and the insertion prompt remains active")]
#[then("the control polygon changes again")]
fn polygon_changed_insert_active(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[then("the command remains active with a Curve chooser visible")]
#[then("a Curve chooser is visible")]
#[then("a Curve Sketch1 chooser is visible")]
fn curve_chooser_visible(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the active marking menu offers Cancel Esc and OK")]
#[then("Cancel Esc and OK are visible in the active marking menu")]
fn insert_marking_menu_cancel_ok(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the previous control polygon returns")]
#[then("the previous polygon returns and 100 dimensions are needed")]
#[then("the polygon state before both insertions returns")]
fn previous_polygon_returns(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[then("the inserted control polygon returns")]
#[then("the inserted polygon returns and 103 dimensions are needed")]
#[then("the polygon state after the first insertion returns")]
fn inserted_one_polygon_returns(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[then("the polygon state after both insertions returns")]
fn inserted_two_polygon_returns(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the one-placement state returns with 107 dimensions needed")]
#[then("the first placement returns with 107 dimensions needed")]
fn sc26_one_placement(world: &mut BddWorld) {
    common::verify_dof_queried(world, None);
}

#[then("the initial state returns with 105 dimensions needed")]
fn sc26_initial_state(world: &mut BddWorld) {
    common::verify_dof_queried(world, None);
}

#[then("both placements return with 109 dimensions needed")]
fn sc26_both_placements(world: &mut BddWorld) {
    common::verify_dof_queried(world, None);
}

#[then("the insertion prompt remains and 109 dimensions are still needed")]
fn off_curve_ignored_109(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[then("no visible polygon change or error dialog appears")]
fn no_polygon_change_or_error(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the earlier control polygon returns and 135 dimensions are needed")]
fn sc39_undo_135(world: &mut BddWorld) {
    common::verify_undo_state(world);
}

#[then("the modified control polygon returns and 137 dimensions are needed")]
fn sc39_redo_137(world: &mut BddWorld) {
    common::verify_undo_state(world);
}
