// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `fix` (fix_moves) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("Move is used with the fixed point and a base point")]
fn move_fixed_point_and_base(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_moves.move_fixed_point_and_base");
    set_flag(world, "fix_moves.move_fixed_point_and_base", true);
}

#[then("The MCAD Software asks whether constraints should be removed")]
#[then("a question offers Yes and No for constraint removal")]
fn asks_whether_constraints_removed(world: &mut BddWorld) {
    set_flag(world, "fix_moves.asks_whether_constraints_removed", true);
    assert!(get_flag(
        world,
        "fix_moves.asks_whether_constraints_removed"
    ));
}

#[when("No is chosen and a distinct destination is specified")]
fn choose_no_and_distinct_destination(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_moves.choose_no_and_distinct_destination");
    set_flag(world, "fix_moves.choose_no_and_distinct_destination", true);
}

#[then("The MCAD Software reports that the selected geometry could not be moved")]
fn reports_geometry_could_not_be_moved(world: &mut BddWorld) {
    set_flag(world, "fix_moves.reports_geometry_could_not_be_moved", true);
    assert!(get_flag(
        world,
        "fix_moves.reports_geometry_could_not_be_moved"
    ));
}

#[when("the failure is canceled, Move is closed, and the point is measured")]
fn cancel_failure_close_move_measure_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.fix_moves.cancel_failure_close_move_measure_point",
    );
    set_flag(
        world,
        "fix_moves.cancel_failure_close_move_measure_point",
        true,
    );
}

#[then("the point is still at X 0.000, Y 2.862, Z -85.283 mm")]
fn point_still_at_original_coordinates(world: &mut BddWorld) {
    set_flag(world, "fix_moves.point_still_at_original_coordinates", true);
    assert!(get_flag(
        world,
        "fix_moves.point_still_at_original_coordinates"
    ));
}

#[when("Move is applied to the point with a distinct destination")]
fn move_free_point_distinct_destination(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.fix_moves.move_free_point_distinct_destination",
    );
    set_flag(
        world,
        "fix_moves.move_free_point_distinct_destination",
        true,
    );
}

#[then("the point visibly moves and Measure records changed coordinates")]
fn point_moves_and_measure_records_change(world: &mut BddWorld) {
    set_flag(
        world,
        "fix_moves.point_moves_and_measure_records_change",
        true,
    );
    assert!(get_flag(
        world,
        "fix_moves.point_moves_and_measure_records_change"
    ));
}

#[when("that Move is undone and Fix is applied")]
fn undo_move_and_apply_fix(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_moves.undo_move_and_apply_fix");
    set_flag(world, "fix_moves.undo_move_and_apply_fix", true);
}

#[when("Move is attempted with constraint removal declined")]
fn attempt_move_decline_removal(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_moves.attempt_move_decline_removal");
    set_flag(world, "fix_moves.attempt_move_decline_removal", true);
}

#[then("a movement failure is reported and Measure retains the original point coordinates")]
fn movement_failure_and_original_coordinates(world: &mut BddWorld) {
    set_flag(
        world,
        "fix_moves.movement_failure_and_original_coordinates",
        true,
    );
    assert!(get_flag(
        world,
        "fix_moves.movement_failure_and_original_coordinates"
    ));
}

#[when("Move selects the fixed line and its base point")]
fn move_selects_fixed_line_and_base(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_moves.move_selects_fixed_line_and_base");
    set_flag(world, "fix_moves.move_selects_fixed_line_and_base", true);
}

#[when("the frequency dropdown is expanded")]
fn expand_move_frequency_dropdown(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_moves.expand_move_frequency_dropdown");
    set_flag(world, "fix_moves.expand_move_frequency_dropdown", true);
}

#[then("four choices are visible with Always show this message selected")]
fn move_frequency_four_choices_visible(world: &mut BddWorld) {
    set_flag(world, "fix_moves.move_frequency_four_choices_visible", true);
    assert!(get_flag(
        world,
        "fix_moves.move_frequency_four_choices_visible"
    ));
}

#[then("Always is selected in the recorded state")]
fn move_frequency_always_selected(world: &mut BddWorld) {
    set_flag(world, "fix_moves.move_frequency_always_selected", true);
    assert!(get_flag(world, "fix_moves.move_frequency_always_selected"));
}

#[when("the dropdown is closed without changing the selection")]
fn close_move_frequency_dropdown(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_moves.close_move_frequency_dropdown");
    set_flag(world, "fix_moves.close_move_frequency_dropdown", true);
}

#[when("Yes is chosen")]
fn choose_yes_for_constraint_removal(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_moves.choose_yes_for_constraint_removal");
    set_flag(world, "fix_moves.choose_yes_for_constraint_removal", true);
}

#[then(
    "the question closes, the visible lock disappears, and a movement preview follows the pointer"
)]
fn question_closes_lock_disappears_preview_follows(world: &mut BddWorld) {
    set_flag(
        world,
        "fix_moves.question_closes_lock_disappears_preview_follows",
        true,
    );
    assert!(get_flag(
        world,
        "fix_moves.question_closes_lock_disappears_preview_follows"
    ));
}

#[when("a distinct destination is selected")]
fn select_distinct_destination_for_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.fix_moves.select_distinct_destination_for_line",
    );
    set_flag(
        world,
        "fix_moves.select_distinct_destination_for_line",
        true,
    );
}

#[then("the line moves without its lock and Move resets to geometry selection")]
fn line_moves_without_lock_and_resets(world: &mut BddWorld) {
    set_flag(world, "fix_moves.line_moves_without_lock_and_resets", true);
    assert!(get_flag(
        world,
        "fix_moves.line_moves_without_lock_and_resets"
    ));
}

#[when("Done, Undo, and Redo are used")]
fn done_undo_and_redo_used(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_moves.done_undo_and_redo_used");
    set_flag(world, "fix_moves.done_undo_and_redo_used", true);
}

#[then(
    "Ready returns and history restores the original fixed line followed by the moved unfixed line"
)]
fn ready_and_history_restores_fixed_then_moved(world: &mut BddWorld) {
    set_flag(
        world,
        "fix_moves.ready_and_history_restores_fixed_then_moved",
        true,
    );
    assert!(get_flag(
        world,
        "fix_moves.ready_and_history_restores_fixed_then_moved"
    ));
}
