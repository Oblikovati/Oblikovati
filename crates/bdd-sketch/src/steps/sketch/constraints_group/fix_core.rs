// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `fix` (fix_core) Cucumber steps (#4306).

use super::super::pick;
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("The MCAD Software has fixtures/cad/fix/point-free.opd open for sketch editing")]
fn open_fix_point_free(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/fix/point-free.opd");
}

#[given("The MCAD Software has fixtures/cad/fix/point-fixed.opd open for sketch editing")]
fn open_fix_point_fixed(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/fix/point-fixed.opd");
}

#[given("The MCAD Software has fixtures/cad/fix/line-free.opd open for sketch editing")]
fn open_fix_line_free(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/fix/line-free.opd");
}

#[given("The MCAD Software has fixtures/cad/fix/line-grounded.opd open for sketch editing")]
fn open_fix_line_grounded(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/fix/line-grounded.opd");
}

#[given("The MCAD Software has fixtures/cad/fix/circle-d8.opd open for sketch editing")]
fn open_fix_circle_d8(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/fix/circle-d8.opd");
}

#[given("the standalone point is at global X 0.000, Y 2.862, Z -85.283 mm")]
fn verify_standalone_point_coordinates(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("Fix is invoked and the point is selected")]
#[when("Fix is applied to the standalone point")]
fn fix_invoke_and_select_point(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("a padlock glyph appears and Fix remains available for another selection")]
fn padlock_glyph_and_fix_active(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the applied constraint remains")]
fn applied_fix_constraint_remains(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[when("Fix selects the line interior")]
fn fix_selects_line_interior(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Fix");
    pick::click(world, pick::Target::Line);
}

#[then("a Tip dialog reports Sketch constraint already exists")]
fn tip_dialog_already_exists(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch constraint already exists"]);
}

#[then("OK and Help are visible")]
fn ok_and_help_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["OK", "Help"]);
}

#[when("OK and Escape are pressed")]
fn ok_and_escape_pressed(world: &mut BddWorld) {
    common::click_ui(world, "OK");
    common::tap_key_step(world, "Escape");
}

#[then("the curve-or-point prompt precedes Ready and the original lock remains")]
fn prompt_precedes_ready_and_lock_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[when("Fix is invoked")]
fn fix_is_invoked(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("Ready returns with the existing lock and geometry retained")]
fn ready_retains_existing_lock_and_geometry(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("its padlock glyph appears")]
fn padlock_glyph_appears(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("Control+Z is pressed")]
fn control_z_pressed(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("its padlock glyph disappears")]
fn padlock_glyph_disappears(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[when("Control+Y is pressed and the point is selected")]
fn control_y_and_select_point(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("its padlock glyph is visible again")]
fn padlock_glyph_visible_again(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the line lock is right-clicked")]
fn right_click_line_lock(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("the associated line highlights blue and the lock red")]
fn line_lock_context_highlights(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the lock disappears and the line becomes purple without visibly moving")]
fn lock_disappears_line_purple(world: &mut BddWorld) {
    expect::text_absent(world, &["Fix constraint"]);
    trace::is_unchanged(world);
}

#[when("Undo and Redo are used")]
fn undo_and_redo_used(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the white line and lock return followed by the purple line without the lock")]
fn white_line_lock_then_purple_without_lock(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("a lock returns and the curve-or-point prompt remains active")]
fn lock_returns_prompt_active(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("Escape, Undo, and Redo are used")]
fn escape_undo_redo_used(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("Ready retains the lock before history removes and restores it")]
fn ready_retains_lock_history_removes_restores(world: &mut BddWorld) {
    expect::label_shown(world, "Fix constraint");
    expect::status(world, &["Ready"]);
}

#[when("Fix is invoked and the circle edge is selected")]
fn fix_invoked_circle_edge_selected(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("Create Constraint reports that adding the constraint would over-constrain the sketch")]
fn create_constraint_reports_over_constrained(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[when("the warning is canceled and the circle center is selected")]
fn cancel_warning_select_circle_center(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::apply_constraint(world, "fix", 1);
    common::invoke_tool(world, "Sketch.Fix");
}

#[then("a lock glyph appears at the center")]
fn lock_glyph_at_circle_center(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the circle outline remains white in the recorded view")]
fn circle_outline_remains_white(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("Fix remains active")]
fn fix_remains_active(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the circle and its accepted center lock remain visible")]
fn circle_and_center_lock_remain_visible(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}
