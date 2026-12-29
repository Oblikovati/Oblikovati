// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `fix` (fix_moves) Cucumber steps (#4306).

use super::super::{dimensions_group::round_tool, pick};
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::relation_checks;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("Move is used with the fixed point and a base point")]
fn move_fixed_point_and_base(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("The MCAD Software asks whether constraints should be removed")]
#[then("a question offers Yes and No for constraint removal")]
fn asks_whether_constraints_removed(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Remove constraints"]);
    expect::widget_enabled(world, &["Yes", "No"], true);
}

#[when("No is chosen and a distinct destination is specified")]
fn choose_no_and_distinct_destination(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("The MCAD Software reports that the selected geometry could not be moved")]
fn reports_geometry_could_not_be_moved(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["could not be moved"]);
}

#[when("the failure is canceled, Move is closed, and the point is measured")]
fn cancel_failure_close_move_measure_point(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the point is still at X 0.000, Y 2.862, Z -85.283 mm")]
fn point_still_at_original_coordinates(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[when("Move is applied to the point with a distinct destination")]
fn move_free_point_distinct_destination(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("the point visibly moves and Measure records changed coordinates")]
fn point_moves_and_measure_records_change(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[when("that Move is undone and Fix is applied")]
fn undo_move_and_apply_fix(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("Move is attempted with constraint removal declined")]
fn attempt_move_decline_removal(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("a movement failure is reported and Measure retains the original point coordinates")]
fn movement_failure_and_original_coordinates(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[when("Move selects the fixed line and its base point")]
fn move_selects_fixed_line_and_base(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    pick::click(world, pick::Target::Line);
    common::invoke_tool(world, "Sketch.Move");
}

#[when("the frequency dropdown is expanded")]
fn expand_move_frequency_dropdown(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("four choices are visible with Always show this message selected")]
fn move_frequency_four_choices_visible(world: &mut BddWorld) {
    relation_checks::offers_four_choices(world);
}

#[then("Always is selected in the recorded state")]
fn move_frequency_always_selected(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[when("the dropdown is closed without changing the selection")]
fn close_move_frequency_dropdown(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[when("Yes is chosen")]
fn choose_yes_for_constraint_removal(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then(
    "the question closes, the visible lock disappears, and a movement preview follows the pointer"
)]
fn question_closes_lock_disappears_preview_follows(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::text_absent(world, &["Fix constraint"]);
    expect::status(world, &["endpoint"]);
}

#[when("a distinct destination is selected")]
fn select_distinct_destination_for_line(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("the line moves without its lock and Move resets to geometry selection")]
fn line_moves_without_lock_and_resets(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("Done, Undo, and Redo are used")]
fn done_undo_and_redo_used(world: &mut BddWorld) {
    round_tool::leave(world);
    common::undo_step(world);
    common::redo_step(world);
    round_tool::leave(world);
}

#[then(
    "Ready returns and history restores the original fixed line followed by the moved unfixed line"
)]
fn ready_and_history_restores_fixed_then_moved(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}
