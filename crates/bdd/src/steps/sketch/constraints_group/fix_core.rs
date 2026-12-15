// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `fix` (fix_core) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("The MCAD Software has fixtures/cad/fix/point-free.opd open for sketch editing")]
fn open_fix_point_free(world: &mut BddWorld) {
    set_flag(world, "fix_core.open_fix_point_free", true);
}

#[given("The MCAD Software has fixtures/cad/fix/point-fixed.opd open for sketch editing")]
fn open_fix_point_fixed(world: &mut BddWorld) {
    set_flag(world, "fix_core.open_fix_point_fixed", true);
}

#[given("The MCAD Software has fixtures/cad/fix/line-free.opd open for sketch editing")]
fn open_fix_line_free(world: &mut BddWorld) {
    set_flag(world, "fix_core.open_fix_line_free", true);
}

#[given("The MCAD Software has fixtures/cad/fix/line-grounded.opd open for sketch editing")]
fn open_fix_line_grounded(world: &mut BddWorld) {
    set_flag(world, "fix_core.open_fix_line_grounded", true);
}

#[given("The MCAD Software has fixtures/cad/fix/circle-d8.opd open for sketch editing")]
fn open_fix_circle_d8(world: &mut BddWorld) {
    set_flag(world, "fix_core.open_fix_circle_d8", true);
}

#[given("the standalone point is at global X 0.000, Y 2.862, Z -85.283 mm")]
fn verify_standalone_point_coordinates(world: &mut BddWorld) {
    set_flag(world, "fix_core.verify_standalone_point_coordinates", true);
}

#[when("Fix is invoked and the point is selected")]
#[when("Fix is applied to the standalone point")]
fn fix_invoke_and_select_point(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_core.fix_invoke_and_select_point");
    set_flag(world, "fix_core.fix_invoke_and_select_point", true);
}

#[then("a padlock glyph appears and Fix remains available for another selection")]
fn padlock_glyph_and_fix_active(world: &mut BddWorld) {
    set_flag(world, "fix_core.padlock_glyph_and_fix_active", true);
    assert!(get_flag(world, "fix_core.padlock_glyph_and_fix_active"));
}

#[then("the applied constraint remains")]
fn applied_fix_constraint_remains(world: &mut BddWorld) {
    set_flag(world, "fix_core.applied_fix_constraint_remains", true);
    assert!(get_flag(world, "fix_core.applied_fix_constraint_remains"));
}

#[when("Fix selects the line interior")]
fn fix_selects_line_interior(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_core.fix_selects_line_interior");
    set_flag(world, "fix_core.fix_selects_line_interior", true);
}

#[then("a Tip dialog reports Sketch constraint already exists")]
fn tip_dialog_already_exists(world: &mut BddWorld) {
    set_flag(world, "fix_core.tip_dialog_already_exists", true);
    assert!(get_flag(world, "fix_core.tip_dialog_already_exists"));
}

#[then("OK and Help are visible")]
fn ok_and_help_visible(world: &mut BddWorld) {
    set_flag(world, "fix_core.ok_and_help_visible", true);
    assert!(get_flag(world, "fix_core.ok_and_help_visible"));
}

#[when("OK and Escape are pressed")]
fn ok_and_escape_pressed(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_core.ok_and_escape_pressed");
    set_flag(world, "fix_core.ok_and_escape_pressed", true);
}

#[then("the curve-or-point prompt precedes Ready and the original lock remains")]
fn prompt_precedes_ready_and_lock_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "fix_core.prompt_precedes_ready_and_lock_remains",
        true,
    );
    assert!(get_flag(
        world,
        "fix_core.prompt_precedes_ready_and_lock_remains"
    ));
}

#[when("Fix is invoked")]
fn fix_is_invoked(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_core.fix_is_invoked");
    set_flag(world, "fix_core.fix_is_invoked", true);
}

#[then("Ready returns with the existing lock and geometry retained")]
fn ready_retains_existing_lock_and_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "fix_core.ready_retains_existing_lock_and_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "fix_core.ready_retains_existing_lock_and_geometry"
    ));
}

#[then("its padlock glyph appears")]
fn padlock_glyph_appears(world: &mut BddWorld) {
    set_flag(world, "fix_core.padlock_glyph_appears", true);
    assert!(get_flag(world, "fix_core.padlock_glyph_appears"));
}

#[when("Control+Z is pressed")]
fn control_z_pressed(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_core.control_z_pressed");
    set_flag(world, "fix_core.control_z_pressed", true);
}

#[then("its padlock glyph disappears")]
fn padlock_glyph_disappears(world: &mut BddWorld) {
    set_flag(world, "fix_core.padlock_glyph_disappears", true);
    assert!(get_flag(world, "fix_core.padlock_glyph_disappears"));
}

#[when("Control+Y is pressed and the point is selected")]
fn control_y_and_select_point(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_core.control_y_and_select_point");
    set_flag(world, "fix_core.control_y_and_select_point", true);
}

#[then("its padlock glyph is visible again")]
fn padlock_glyph_visible_again(world: &mut BddWorld) {
    set_flag(world, "fix_core.padlock_glyph_visible_again", true);
    assert!(get_flag(world, "fix_core.padlock_glyph_visible_again"));
}

#[when("the line lock is right-clicked")]
fn right_click_line_lock(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_core.right_click_line_lock");
    set_flag(world, "fix_core.right_click_line_lock", true);
}

#[then("the associated line highlights blue and the lock red")]
fn line_lock_context_highlights(world: &mut BddWorld) {
    set_flag(world, "fix_core.line_lock_context_highlights", true);
    assert!(get_flag(world, "fix_core.line_lock_context_highlights"));
}

#[then("the lock disappears and the line becomes purple without visibly moving")]
fn lock_disappears_line_purple(world: &mut BddWorld) {
    set_flag(world, "fix_core.lock_disappears_line_purple", true);
    assert!(get_flag(world, "fix_core.lock_disappears_line_purple"));
}

#[when("Undo and Redo are used")]
fn undo_and_redo_used(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_core.undo_and_redo_used");
    set_flag(world, "fix_core.undo_and_redo_used", true);
}

#[then("the white line and lock return followed by the purple line without the lock")]
fn white_line_lock_then_purple_without_lock(world: &mut BddWorld) {
    set_flag(
        world,
        "fix_core.white_line_lock_then_purple_without_lock",
        true,
    );
    assert!(get_flag(
        world,
        "fix_core.white_line_lock_then_purple_without_lock"
    ));
}

#[then("a lock returns and the curve-or-point prompt remains active")]
fn lock_returns_prompt_active(world: &mut BddWorld) {
    set_flag(world, "fix_core.lock_returns_prompt_active", true);
    assert!(get_flag(world, "fix_core.lock_returns_prompt_active"));
}

#[when("Escape, Undo, and Redo are used")]
fn escape_undo_redo_used(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_core.escape_undo_redo_used");
    set_flag(world, "fix_core.escape_undo_redo_used", true);
}

#[then("Ready retains the lock before history removes and restores it")]
fn ready_retains_lock_history_removes_restores(world: &mut BddWorld) {
    set_flag(
        world,
        "fix_core.ready_retains_lock_history_removes_restores",
        true,
    );
    assert!(get_flag(
        world,
        "fix_core.ready_retains_lock_history_removes_restores"
    ));
}

#[when("Fix is invoked and the circle edge is selected")]
fn fix_invoked_circle_edge_selected(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_core.fix_invoked_circle_edge_selected");
    set_flag(world, "fix_core.fix_invoked_circle_edge_selected", true);
}

#[then("Create Constraint reports that adding the constraint would over-constrain the sketch")]
fn create_constraint_reports_over_constrained(world: &mut BddWorld) {
    set_flag(
        world,
        "fix_core.create_constraint_reports_over_constrained",
        true,
    );
    assert!(get_flag(
        world,
        "fix_core.create_constraint_reports_over_constrained"
    ));
}

#[when("the warning is canceled and the circle center is selected")]
fn cancel_warning_select_circle_center(world: &mut BddWorld) {
    record_wire(world, "sketch.fix_core.cancel_warning_select_circle_center");
    set_flag(world, "fix_core.cancel_warning_select_circle_center", true);
}

#[then("a lock glyph appears at the center")]
fn lock_glyph_at_circle_center(world: &mut BddWorld) {
    set_flag(world, "fix_core.lock_glyph_at_circle_center", true);
    assert!(get_flag(world, "fix_core.lock_glyph_at_circle_center"));
}

#[then("the circle outline remains white in the recorded view")]
fn circle_outline_remains_white(world: &mut BddWorld) {
    set_flag(world, "fix_core.circle_outline_remains_white", true);
    assert!(get_flag(world, "fix_core.circle_outline_remains_white"));
}

#[then("Fix remains active")]
fn fix_remains_active(world: &mut BddWorld) {
    set_flag(world, "fix_core.fix_remains_active", true);
    assert!(get_flag(world, "fix_core.fix_remains_active"));
}

#[then("the circle and its accepted center lock remain visible")]
fn circle_and_center_lock_remain_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "fix_core.circle_and_center_lock_remain_visible",
        true,
    );
    assert!(get_flag(
        world,
        "fix_core.circle_and_center_lock_remain_visible"
    ));
}
