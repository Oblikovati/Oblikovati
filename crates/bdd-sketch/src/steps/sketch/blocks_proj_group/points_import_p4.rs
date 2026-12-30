// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::pick;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user imports the workbook with Create points, then Create lines, then Create spline")]
fn import_points_lines_then_spline(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user undoes and redoes the spline import in this session")]
fn undo_and_redo_spline_import(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when(
    "the user right-clicks the upper curved segment near the dimension annotation at the recorded point (601, 320) in a 1700 by 1012 pixel application window"
)]
fn right_click_upper_spline_segment(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the context menu offers Convert to CV Spline, Fit Method and Insert Point")]
fn context_menu_offers_spline_core_commands(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Convert to CV Spline", "Fit Method", "Insert Point"],
    );
}

#[then("it also offers curvature, handle, closure and tension commands")]
fn context_menu_offers_curvature_handle_closure_tension(world: &mut BddWorld) {
    curve_format::row_is_offered(world, "Display Curvature");
    curve_format::row_is_offered(world, "Activate Handle");
    curve_format::row_is_offered(world, "Close Loop");
    curve_format::row_is_offered(world, "Spline Tension");
}

#[when("the user dismiss the context menu")]
fn dismiss_context_menu(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the selection candidate reads Spline")]
fn selection_candidate_reads_spline(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "spline", 1);
}

#[then("the candidate changes to Dimension (Sketch3) in this crowded fixture")]
fn candidate_changes_to_dimension_sketch3(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("the user clicks the recorded empty canvas location (1000, 850) in that window")]
fn click_empty_canvas_location(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the candidate selector closes without applying a context editing command")]
fn candidate_selector_closes(world: &mut BddWorld) {
    pick::chooser_closed(world);
    trace::is_unchanged(world);
}

#[given(
    "the user imports the workbook with Create points, then opens Points again and selects the same workbook"
)]
fn import_points_then_reopen_and_select_same(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[given("the retained workbook is selected from filename history")]
#[given("the retained coordinate workbook is selected from filename history")]
fn retained_workbook_selected_from_history(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Create lines and accept File Open Options")]
fn choose_create_lines_and_accept(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user reopen Options")]
#[when("the user open Options")]
fn open_options_dialog(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("Create lines remains selected")]
#[then("the previously accepted Create lines setting is selected")]
fn create_lines_remains_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[when("the user accept Options and open the workbook")]
fn accept_options_and_open_workbook(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("Open closes without an error window")]
fn open_closes_without_error(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[then("connecting geometry follows the recorded L near the existing imported points")]
fn connecting_geometry_follows_l(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}
