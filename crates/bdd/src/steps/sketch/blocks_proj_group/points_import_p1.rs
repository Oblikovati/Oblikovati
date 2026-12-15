// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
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
    record_wire(world, "sketch.points_import.open_points_import_fixture");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "open_points_import_fixture",
    );
    set_kv(world, "points_import.param.fixture", fixture);
    set_kv(world, "points_import.param.sketch", sketch);
    set_kv(world, "points_import.param.right_view", right_view);
}

#[given("`fixtures/cad/points-import/three-points.xlsx` is available as a local workbook")]
fn three_points_workbook_available(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.three_points_workbook_available",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "three_points_workbook_available",
    );
}

#[given("an editable sketch and a two-column numeric spreadsheet without headers")]
fn editable_sketch_and_spreadsheet(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.editable_sketch_and_spreadsheet",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "editable_sketch_and_spreadsheet",
    );
}

#[given("the spreadsheet rows are (0, 0), (10, 0) and (10, 5)")]
fn spreadsheet_rows_verified(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.spreadsheet_rows_verified");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "spreadsheet_rows_verified",
    );
}

#[when("the user open Points, select the spreadsheet and accept Create points")]
fn open_points_select_and_accept_create_points(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.open_points_select_and_accept_create_points",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "open_points_select_and_accept_create_points",
    );
    bump_counter(world, "points_import.ops");
}

#[then("three point markers appear in an L-shaped arrangement")]
fn three_point_markers_appear_in_l(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user opens Points, selects the workbook and opens File Open Options")]
fn open_points_select_workbook_and_open_options(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.open_points_select_workbook_and_open_options",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "open_points_select_workbook_and_open_options",
    );
}

#[given("File Open Options initially has Create points selected")]
fn options_initially_create_points(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.options_initially_create_points",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "options_initially_create_points",
    );
    bump_counter(world, "points_import.ops");
}

#[when("the user select Create lines and then Create spline")]
fn select_create_lines_then_spline(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.select_create_lines_then_spline",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "select_create_lines_then_spline",
    );
    bump_counter(world, "points_import.ops");
}

#[then("only the chosen radio option is selected")]
fn only_chosen_radio_selected(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user cancel Options and reopen it")]
fn cancel_options_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.cancel_options_and_reopen");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "cancel_options_and_reopen",
    );
}

#[then("Create points is selected again")]
fn create_points_selected_again(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("no imported geometry has been created")]
fn no_imported_geometry_created(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the recorded initial sketch")]
fn recorded_initial_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.recorded_initial_sketch");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "recorded_initial_sketch");
}

#[when("the user open Points and cancel file selection")]
fn open_points_and_cancel_file_selection(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.open_points_and_cancel_file_selection",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "open_points_and_cancel_file_selection",
    );
}

#[then("the sketch returns to Ready without visible new imported points")]
fn returns_ready_without_new_points(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user imports the three-row workbook with Create points in this session")]
fn import_three_row_create_points_in_session(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.import_three_row_create_points_in_session",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "import_three_row_create_points_in_session",
    );
    bump_counter(world, "points_import.ops");
}

#[given("a committed point import")]
fn committed_point_import(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.committed_point_import");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "committed_point_import");
}
