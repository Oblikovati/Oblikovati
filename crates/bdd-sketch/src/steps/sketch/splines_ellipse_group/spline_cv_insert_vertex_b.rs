// SPDX-License-Identifier: GPL-2.0-only
//! Checks of Insert Vertex on a planar control-vertex spline (#4306, #4430).

use super::{super::pick, spline_history};
use crate::{steps::expect, world::BddWorld};
use cucumber::then;

#[then("the prompt requests a position on the spline for more control")]
#[then("the insertion command remains active")]
fn insert_vertex_prompt_active(world: &mut BddWorld) {
    spline_history::asks_for_place(world);
}

#[then(regex = r"^the (?:control )?polygon changes(?: again)? and (\d+) dimensions are needed$")]
fn polygon_changed_with_count(world: &mut BddWorld, count: i64) {
    spline_history::added_one(world);
    expect::dimensions_needed(world, count);
}

#[then("the control polygon changes and the insertion command remains active")]
#[then("the control polygon changes and the insertion prompt remains active")]
#[then("the control polygon changes again")]
fn polygon_changed_insert_active(world: &mut BddWorld) {
    spline_history::added_one(world);
    spline_history::asks_for_place(world);
}

#[then("the chooser disappears while the insertion prompt remains")]
#[then("the chooser closes while the insertion prompt remains")]
fn chooser_gone_prompt_remains(world: &mut BddWorld) {
    expect::text_absent(world, &["Show candidates"]);
    spline_history::asks_for_place(world);
}

#[then("Ready is restored and the insertion remains")]
#[then("Ready returns and the insertion remains")]
#[then("Ready returns retaining the modified control polygon")]
#[then("Ready returns and both inserted vertices remain")]
#[then("Ready returns and both insertions remain")]
#[then("Ready returns with both placements retained")]
fn ready_with_insertions_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    spline_history::added_one(world);
    spline_history::is_at(world, 0);
}

#[then(
    regex = r"^Ready returns (?:with|and) the insertion (?:retained and|remains with) (\d+) dimensions needed$"
)]
fn ready_with_insertion_and_count(world: &mut BddWorld, count: i64) {
    ready_with_insertions_retained(world);
    expect::dimensions_needed(world, count);
}

#[then("the sketch still shows 135 dimensions needed")]
fn sc10_after_undo(world: &mut BddWorld) {
    expect::dimensions_needed(world, 135);
}

#[then("the sketch again shows 135 dimensions needed")]
fn sc10_after_redo(world: &mut BddWorld) {
    expect::dimensions_needed(world, 135);
}

#[then("the command remains active with a Curve chooser visible")]
#[then("a Curve chooser is visible")]
#[then("a Curve Sketch1 chooser is visible")]
fn curve_chooser_visible(world: &mut BddWorld) {
    spline_history::asks_for_place(world);
    pick::cue_is_shown(world, "Curve");
}

#[then("the active marking menu offers Cancel Esc and OK")]
#[then("Cancel Esc and OK are visible in the active marking menu")]
fn insert_marking_menu_cancel_ok(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_shown(world, &["Cancel Esc", "OK"]);
}

#[then("the previous control polygon returns")]
#[then("the polygon state after the first insertion returns")]
fn polygon_of_one_step_returns(world: &mut BddWorld) {
    spline_history::is_at(world, 1);
}

#[then("the polygon state before both insertions returns")]
fn polygon_before_both_returns(world: &mut BddWorld) {
    spline_history::is_at(world, 2);
}

#[then("the inserted control polygon returns")]
#[then("the polygon state after both insertions returns")]
fn inserted_polygon_returns(world: &mut BddWorld) {
    spline_history::is_at(world, 0);
}

#[then(
    regex = r"^the (?:previous|earlier control) polygon returns and (\d+) dimensions are needed$"
)]
#[then(
    regex = r"^the (?:one-placement state|first placement) returns with (\d+) dimensions needed$"
)]
fn polygon_and_count_of_one_step_return(world: &mut BddWorld, count: i64) {
    spline_history::is_at(world, 1);
    expect::dimensions_needed(world, count);
}

#[then("the initial state returns with 105 dimensions needed")]
fn sc26_initial_state(world: &mut BddWorld) {
    spline_history::is_at(world, 2);
    expect::dimensions_needed(world, 105);
}

#[then(
    regex = r"^the (?:inserted|modified control) polygon returns and (\d+) dimensions are needed$"
)]
#[then(regex = r"^both placements return with (\d+) dimensions needed$")]
fn last_polygon_and_count_return(world: &mut BddWorld, count: i64) {
    spline_history::is_at(world, 0);
    expect::dimensions_needed(world, count);
}

#[then("the insertion prompt remains and 109 dimensions are still needed")]
fn off_curve_ignored_109(world: &mut BddWorld) {
    spline_history::asks_for_place(world);
    expect::dimensions_needed(world, 109);
}

#[then("no visible polygon change or error dialog appears")]
fn no_polygon_change_or_error(world: &mut BddWorld) {
    spline_history::is_at(world, 0);
    expect::no_dialog_except(world, &["Insert Spline Point"]);
}
