// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `fix` (fix_moves) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("Move is used with the fixed point and a base point")]
fn move_fixed_point_and_base(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("The MCAD Software asks whether constraints should be removed")]
#[then("a question offers Yes and No for constraint removal")]
fn asks_whether_constraints_removed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("No is chosen and a distinct destination is specified")]
fn choose_no_and_distinct_destination(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("The MCAD Software reports that the selected geometry could not be moved")]
fn reports_geometry_could_not_be_moved(_world: &mut BddWorld) {
    expect::not_implemented(
        "The MCAD Software reports that the selected geometry could not be moved",
    );
}

#[when("the failure is canceled, Move is closed, and the point is measured")]
fn cancel_failure_close_move_measure_point(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the point is still at X 0.000, Y 2.862, Z -85.283 mm")]
fn point_still_at_original_coordinates(_world: &mut BddWorld) {
    expect::not_implemented("the point is still at X 0.000, Y 2.862, Z -85.283 mm");
}

#[when("Move is applied to the point with a distinct destination")]
fn move_free_point_distinct_destination(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("the point visibly moves and Measure records changed coordinates")]
fn point_moves_and_measure_records_change(_world: &mut BddWorld) {
    expect::not_implemented("the point visibly moves and Measure records changed coordinates");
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
fn movement_failure_and_original_coordinates(_world: &mut BddWorld) {
    expect::not_implemented(
        "a movement failure is reported and Measure retains the original point coordinates",
    );
}

#[when("Move selects the fixed line and its base point")]
fn move_selects_fixed_line_and_base(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[when("the frequency dropdown is expanded")]
fn expand_move_frequency_dropdown(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("four choices are visible with Always show this message selected")]
fn move_frequency_four_choices_visible(_world: &mut BddWorld) {
    expect::not_implemented("four choices are visible with Always show this message selected");
}

#[then("Always is selected in the recorded state")]
fn move_frequency_always_selected(_world: &mut BddWorld) {
    expect::not_implemented("Always is selected in the recorded state");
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
fn question_closes_lock_disappears_preview_follows(_world: &mut BddWorld) {
    expect::not_implemented(
        "the question closes, the visible lock disappears, and a movement preview follows the pointer",
    );
}

#[when("a distinct destination is selected")]
fn select_distinct_destination_for_line(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("the line moves without its lock and Move resets to geometry selection")]
fn line_moves_without_lock_and_resets(_world: &mut BddWorld) {
    expect::not_implemented(
        "the line moves without its lock and Move resets to geometry selection",
    );
}

#[when("Done, Undo, and Redo are used")]
fn done_undo_and_redo_used(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then(
    "Ready returns and history restores the original fixed line followed by the moved unfixed line"
)]
fn ready_and_history_restores_fixed_then_moved(_world: &mut BddWorld) {
    expect::not_implemented(
        "Ready returns and history restores the original fixed line followed by the moved unfixed line",
    );
}
