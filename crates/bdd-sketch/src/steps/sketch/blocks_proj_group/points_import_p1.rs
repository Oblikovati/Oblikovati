// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use super::{ops, points_tool};
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/points-import/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited( in RIGHT view)?$"
)]
fn open_points_import_fixture(
    world: &mut BddWorld,
    fixture: String,
    sketch: String,
    right_view: String,
) {
    let path = format!("fixtures/cad/points-import/{fixture}.opd");
    ops::open_fixture_on_sketch(world, &path, &sketch);
    ops::apply_view_capture(world, &right_view);
}

#[given("`fixtures/cad/points-import/three-points.xlsx` is available as a local workbook")]
fn three_points_workbook_available(world: &mut BddWorld) {
    points_tool::workbook(world);
}

#[given("an editable sketch and a two-column numeric spreadsheet without headers")]
fn editable_sketch_and_spreadsheet(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    points_tool::workbook_is_ready(world);
}

#[given("the spreadsheet rows are (0, 0), (10, 0) and (10, 5)")]
fn spreadsheet_rows_verified(world: &mut BddWorld) {
    points_tool::workbook_is_ready(world);
}

#[when("the user open Points, select the spreadsheet and accept Create points")]
fn open_points_select_and_accept_create_points(world: &mut BddWorld) {
    points_tool::import(world, points_tool::POINTS);
}

#[then("three point markers appear in an L-shaped arrangement")]
fn three_point_markers_appear_in_l(world: &mut BddWorld) {
    points_tool::came_in(world, points_tool::POINTS);
}

#[given("the user opens Points, selects the workbook and opens File Open Options")]
fn open_points_select_workbook_and_open_options(world: &mut BddWorld) {
    points_tool::open_chooser(world);
    points_tool::choose_workbook(world);
    points_tool::open_options(world);
}

#[given("File Open Options initially has Create points selected")]
fn options_initially_create_points(world: &mut BddWorld) {
    points_tool::form_is(world, points_tool::POINTS);
}

#[when("the user select Create lines and then Create spline")]
fn select_create_lines_then_spline(world: &mut BddWorld) {
    points_tool::choose_form(world, points_tool::LINES);
    points_tool::choose_form(world, points_tool::SPLINE);
}

#[then("only the chosen radio option is selected")]
fn only_chosen_radio_selected(world: &mut BddWorld) {
    points_tool::form_is(world, points_tool::SPLINE);
}

#[when("the user cancel Options and reopen it")]
fn cancel_options_and_reopen(world: &mut BddWorld) {
    points_tool::leave_options(world, "Cancel");
    points_tool::open_options(world);
}

#[then("Create points is selected again")]
fn create_points_selected_again(world: &mut BddWorld) {
    points_tool::form_is(world, points_tool::POINTS);
}

#[then("no imported geometry has been created")]
fn no_imported_geometry_created(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[given("the recorded initial sketch")]
fn recorded_initial_sketch(world: &mut BddWorld) {
    expect::dimensions_needed(world, 237);
}

#[when("the user open Points and cancel file selection")]
fn open_points_and_cancel_file_selection(world: &mut BddWorld) {
    points_tool::open_chooser(world);
    points_tool::cancel_file(world);
}

#[then("the sketch returns to Ready without visible new imported points")]
fn returns_ready_without_new_points(world: &mut BddWorld) {
    points_tool::closed_without_message(world);
    trace::is_unchanged(world);
}

#[given("the user imports the three-row workbook with Create points in this session")]
fn import_three_row_create_points_in_session(world: &mut BddWorld) {
    points_tool::import(world, points_tool::POINTS);
}

#[given("a committed point import")]
fn committed_point_import(world: &mut BddWorld) {
    points_tool::came_in(world, points_tool::POINTS);
}
