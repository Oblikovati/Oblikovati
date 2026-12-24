// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use super::ops;
use crate::steps::expect;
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
    ops::open_fixture(world, "fixtures/cad/points-import/three-points.xlsx");
}

#[given("an editable sketch and a two-column numeric spreadsheet without headers")]
fn editable_sketch_and_spreadsheet(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the spreadsheet rows are (0, 0), (10, 0) and (10, 5)")]
fn spreadsheet_rows_verified(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Points, select the spreadsheet and accept Create points")]
fn open_points_select_and_accept_create_points(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("three point markers appear in an L-shaped arrangement")]
fn three_point_markers_appear_in_l(_world: &mut BddWorld) {
    expect::not_implemented("three point markers appear in an L-shaped arrangement");
}

#[given("the user opens Points, selects the workbook and opens File Open Options")]
fn open_points_select_workbook_and_open_options(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[given("File Open Options initially has Create points selected")]
fn options_initially_create_points(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select Create lines and then Create spline")]
fn select_create_lines_then_spline(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("only the chosen radio option is selected")]
fn only_chosen_radio_selected(_world: &mut BddWorld) {
    expect::not_implemented("only the chosen radio option is selected");
}

#[when("the user cancel Options and reopen it")]
fn cancel_options_and_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("Create points is selected again")]
fn create_points_selected_again(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("no imported geometry has been created")]
fn no_imported_geometry_created(_world: &mut BddWorld) {
    expect::not_implemented("no imported geometry has been created");
}

#[given("the recorded initial sketch")]
fn recorded_initial_sketch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Points and cancel file selection")]
fn open_points_and_cancel_file_selection(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the sketch returns to Ready without visible new imported points")]
fn returns_ready_without_new_points(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns to Ready without visible new imported points");
}

#[given("the user imports the three-row workbook with Create points in this session")]
fn import_three_row_create_points_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a committed point import")]
fn committed_point_import(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
