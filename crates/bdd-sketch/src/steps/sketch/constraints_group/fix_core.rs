// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `fix` (fix_core) Cucumber steps (#4306).

use super::{common, relation_flow, relation_tool};
use crate::steps::drawing::frame_probe::colors_at;
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::{measure_tool, trace, view_colors};
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use std::time::Duration;

pub(super) const FIX: &str = "Fix";
/// The place of the point in the fixtures, as Measure shows it.
pub(super) const AT_START: &str = "0.000, 2.862, -85.283";
/// The colors of geometry that can move, and of geometry that cannot.
const FREE: view_colors::Color = [155, 140, 255];
const SET: view_colors::Color = view_colors::WHITE;

/// The radius of the circle in the fixture, in centimeters.
const RADIUS: f64 = 0.4;

/// The standalone point of the fixtures.
pub(super) fn point(world: &BddWorld) -> Target {
    let points = line_tool::free_points(world);
    *points
        .first()
        .expect("sketch: expected the standalone point")
}

/// The view shows the curve at `target` in `color`, away from the pointer.
fn has_color(world: &mut BddWorld, target: Target, color: view_colors::Color) {
    let [x, y] = pick::locate(world, target);
    let mut seen = Vec::new();
    let settled = wait_for(Duration::from_secs(3), || {
        seen = colors_at(world, [x - 2, y - 2, 5, 5]);
        let mut seen = seen.iter();
        seen.any(|found| view_colors::is_near(*found, color))
            .then_some(())
    });
    assert!(
        settled.is_some(),
        "{target:?}: expected the color {color:?}, got {seen:?}"
    );
}

fn line_has_color(world: &mut BddWorld, color: view_colors::Color) {
    pick::hover(world, Target::Empty);
    let place = relation_tool::beside_mark(world);
    has_color(world, place, color);
}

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
    measure_tool::select(world, &[point(world)]);
    measure_tool::reports_parts(world, &[AT_START]);
    measure_tool::close(world);
}

#[when("Fix is invoked and the point is selected")]
#[when("Fix is applied to the standalone point")]
fn fix_invoke_and_select_point(world: &mut BddWorld) {
    let point = point(world);
    relation_flow::relate(world, FIX, &[point]);
}

#[then("a padlock glyph appears and Fix remains available for another selection")]
fn padlock_glyph_and_fix_active(world: &mut BddWorld) {
    relation_flow::mark_is_there(world, FIX, true);
    trace::is_unchanged(world);
    relation_tool::asks_first(world);
}

#[then("the applied constraint remains")]
fn applied_fix_constraint_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    relation_flow::has(world, FIX, 1);
    relation_flow::mark_is_there(world, FIX, true);
}

#[when("Fix selects the line interior")]
fn fix_selects_line_interior(world: &mut BddWorld) {
    trace::note_start(world);
    relation_tool::select(world, FIX, &[Target::Line]);
}

#[then("a Tip dialog reports Sketch constraint already exists")]
fn tip_dialog_already_exists(world: &mut BddWorld) {
    expect::panel_open(world, &["Tip"], true);
    expect::text_shown(world, &["Sketch constraint already exists"]);
}

#[then("OK and Help are visible")]
fn ok_and_help_visible(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Help"], true);
}

#[when("OK and Escape are pressed")]
fn ok_and_escape_pressed(world: &mut BddWorld) {
    common::click_ui(world, "OK");
    expect::panel_open(world, &["Tip"], false);
    relation_tool::asks_first(world);
    round_tool::leave(world);
}

#[then("the curve-or-point prompt precedes Ready and the original lock remains")]
fn prompt_precedes_ready_and_lock_remains(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, FIX, 1);
    relation_flow::mark_is_there(world, FIX, true);
}

#[when("Fix is invoked")]
fn fix_is_invoked(world: &mut BddWorld) {
    relation_tool::open(world, FIX);
}

#[then("Ready returns with the existing lock and geometry retained")]
fn ready_retains_existing_lock_and_geometry(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, FIX, 1);
    relation_flow::mark_is_there(world, FIX, true);
}

#[then("its padlock glyph appears")]
fn padlock_glyph_appears(world: &mut BddWorld) {
    relation_flow::has(world, FIX, 1);
    relation_flow::mark_is_there(world, FIX, true);
    round_tool::leave(world);
}

#[when("Control+Z is pressed")]
fn control_z_pressed(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("its padlock glyph disappears")]
fn padlock_glyph_disappears(world: &mut BddWorld) {
    relation_flow::has(world, FIX, 0);
    relation_flow::mark_is_there(world, FIX, false);
}

#[when("Control+Y is pressed and the point is selected")]
fn control_y_and_select_point(world: &mut BddWorld) {
    common::redo_step(world);
    relation_flow::has(world, FIX, 1);
    let point = point(world);
    pick::click(world, point);
    expect::selected(world, 1);
}

#[then("its padlock glyph is visible again")]
fn padlock_glyph_visible_again(world: &mut BddWorld) {
    relation_flow::mark_is_there(world, FIX, true);
}

#[when("the line lock is right-clicked")]
fn right_click_line_lock(world: &mut BddWorld) {
    trace::note_start(world);
    relation_flow::open_mark_menu_at_line(world, FIX, 0);
}

#[then("the associated line highlights blue and the lock red")]
fn line_lock_context_highlights(world: &mut BddWorld) {
    relation_flow::lines_are_selected(world, &[0]);
    expect::widget_checked(world, &["Fix constraint"], true);
}

#[then("the lock disappears and the line becomes purple without visibly moving")]
fn lock_disappears_line_purple(world: &mut BddWorld) {
    relation_flow::has(world, FIX, 0);
    relation_flow::mark_is_there(world, FIX, false);
    trace::is_unchanged(world);
    line_has_color(world, FREE);
}

#[when("Undo and Redo are used")]
fn undo_and_redo_used(world: &mut BddWorld) {
    common::undo_step(world);
    relation_flow::has(world, FIX, 1);
    relation_flow::mark_is_there(world, FIX, true);
    line_has_color(world, SET);
    common::redo_step(world);
}

#[then("the white line and lock return followed by the purple line without the lock")]
fn white_line_lock_then_purple_without_lock(world: &mut BddWorld) {
    // The step before saw the line and its lock after Undo.
    relation_flow::has(world, FIX, 0);
    relation_flow::mark_is_there(world, FIX, false);
    line_has_color(world, FREE);
    trace::is_unchanged(world);
}

#[then("a lock returns and the curve-or-point prompt remains active")]
fn lock_returns_prompt_active(world: &mut BddWorld) {
    relation_flow::has(world, FIX, 1);
    relation_flow::mark_is_there(world, FIX, true);
    relation_tool::asks_first(world);
}

#[when("Escape, Undo, and Redo are used")]
fn escape_undo_redo_used(world: &mut BddWorld) {
    round_tool::leave(world);
    relation_flow::has(world, FIX, 1);
    relation_flow::mark_is_there(world, FIX, true);
    relation_flow::undo_then_redo(world);
}

#[then("Ready retains the lock before history removes and restores it")]
fn ready_retains_lock_history_removes_restores(world: &mut BddWorld) {
    relation_flow::came_in_turn(world, FIX, [0, 1]);
    relation_flow::mark_is_there(world, FIX, true);
    relation_flow::ended_unchanged(world, FIX, 1);
}

#[when("Fix is invoked and the circle edge is selected")]
fn fix_invoked_circle_edge_selected(world: &mut BddWorld) {
    trace::note_start(world);
    relation_tool::select(world, FIX, &[Target::CirclePerimeter]);
}

#[then("Create Constraint reports that adding the constraint would over-constrain the sketch")]
fn create_constraint_reports_over_constrained(world: &mut BddWorld) {
    let reason = "Adding this constraint will over-constrain the sketch";
    expect::text_shown(world, &["Create Constraint", reason]);
    relation_flow::has(world, FIX, 0);
}

#[when("the warning is canceled and the circle center is selected")]
fn cancel_warning_select_circle_center(world: &mut BddWorld) {
    relation_tool::cancel_question(world);
    relation_tool::asks_first(world);
    pick::click(world, Target::CircleCenter);
}

#[then("a lock glyph appears at the center")]
fn lock_glyph_at_circle_center(world: &mut BddWorld) {
    relation_flow::has(world, FIX, 1);
    relation_flow::mark_is_there(world, FIX, true);
    trace::is_unchanged(world);
}

#[then("the circle outline remains white in the recorded view")]
fn circle_outline_remains_white(world: &mut BddWorld) {
    pick::hover(world, Target::Empty);
    // The leader of the diameter is also white, thus the check looks at a place away from it.
    let [x, y] = relation_tool::circle_centers(world)[0];
    has_color(world, Target::At([x, y - RADIUS]), SET);
}

#[then("Fix remains active")]
fn fix_remains_active(world: &mut BddWorld) {
    relation_tool::asks_first(world);
}

#[then("the circle and its accepted center lock remain visible")]
fn circle_and_center_lock_remain_visible(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, FIX, 1);
    relation_flow::mark_is_there(world, FIX, true);
}
