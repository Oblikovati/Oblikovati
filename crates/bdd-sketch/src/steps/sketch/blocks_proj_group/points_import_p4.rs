// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306, #4430).

use super::{ops, points_tool};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::splines_ellipse_group::spline_draw;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user imports the workbook with Create points, then Create lines, then Create spline")]
fn import_points_lines_then_spline(world: &mut BddWorld) {
    for form in [points_tool::POINTS, points_tool::LINES, points_tool::SPLINE] {
        points_tool::import(world, form);
    }
}

#[given("the user undoes and redoes the spline import in this session")]
fn undo_and_redo_spline_import(world: &mut BddWorld) {
    ops::undo(world);
    trace::went_away(world);
    ops::redo(world);
    trace::came_back(world);
}

#[when(
    "the user right-clicks the upper curved segment near the dimension annotation at the recorded point (601, 320) in a 1700 by 1012 pixel application window"
)]
fn right_click_upper_spline_segment(world: &mut BddWorld) {
    points_tool::look_at_import(world);
    // The commands of the menu must not change the imported geometry.
    trace::note_start(world);
    open_spline_menu(world);
}

fn open_spline_menu(world: &mut BddWorld) {
    let at = spline_draw::curve_pick_cm(world);
    pick::right_click(world, Target::At(at));
}

#[then("the context menu offers Convert to CV Spline, Fit Method and Insert Point")]
fn context_menu_offers_spline_core_commands(world: &mut BddWorld) {
    for name in ["Convert to CV Spline", "Fit Method", "Insert Point"] {
        curve_format::row_is_offered(world, name);
    }
}

#[then("it also offers curvature, handle, closure and tension commands")]
fn context_menu_offers_curvature_handle_closure_tension(world: &mut BddWorld) {
    for name in ["Display Curvature", "Close Spline", "Spline Tension"] {
        curve_format::row_is_offered(world, name);
    }
    // A handle belongs to a fit point, thus its command is in the menu of that point.
    ops::tap_key(world, "Escape");
    expect::menu_open(world, false);
    spline_draw::open_end_handle_menu(world);
    curve_format::row_is_offered(world, "Activate Handle");
    ops::tap_key(world, "Escape");
    expect::menu_open(world, false);
    points_tool::look_at_import(world);
    open_spline_menu(world);
}

#[when("the user dismiss the context menu")]
fn dismiss_context_menu(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    expect::menu_open(world, false);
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
    pick::click(world, Target::Empty);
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
    points_tool::import(world, points_tool::POINTS);
    points_tool::open_chooser(world);
    points_tool::choose_workbook(world);
}

#[given("the retained workbook is selected from filename history")]
#[given("the retained coordinate workbook is selected from filename history")]
fn retained_workbook_selected_from_history(world: &mut BddWorld) {
    points_tool::has_workbook(world);
}

#[when("the user choose Create lines and accept File Open Options")]
fn choose_create_lines_and_accept(world: &mut BddWorld) {
    points_tool::open_options(world);
    points_tool::choose_form(world, points_tool::LINES);
    points_tool::leave_options(world, "OK");
}

#[when("the user reopen Options")]
#[when("the user open Options")]
fn open_options_dialog(world: &mut BddWorld) {
    points_tool::open_options(world);
}

#[then("Create lines remains selected")]
#[then("the previously accepted Create lines setting is selected")]
fn create_lines_remains_selected(world: &mut BddWorld) {
    points_tool::form_is(world, points_tool::LINES);
}

#[when("the user accept Options and open the workbook")]
fn accept_options_and_open_workbook(world: &mut BddWorld) {
    points_tool::leave_options(world, "OK");
    points_tool::accept_file(world);
}

#[then("Open closes without an error window")]
fn open_closes_without_error(world: &mut BddWorld) {
    points_tool::closed_without_message(world);
}

#[then("connecting geometry follows the recorded L near the existing imported points")]
fn connecting_geometry_follows_l(world: &mut BddWorld) {
    points_tool::came_in(world, points_tool::LINES);
}
