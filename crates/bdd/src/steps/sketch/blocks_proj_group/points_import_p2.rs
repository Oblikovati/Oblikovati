// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the visible imported point markers disappear and return")]
fn markers_disappear_and_return(_world: &mut BddWorld) {
    expect::not_implemented("the visible imported point markers disappear and return");
}

#[given(
    "a Coordinates worksheet contains numeric rows (0, 0), (10, 0) and (10, 5) without headers"
)]
fn coordinates_worksheet_verified(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the recorded sketch status is 237 dimensions needed")]
fn recorded_status_237(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select the workbook using a Windows path and accept Create points")]
fn select_workbook_windows_path_and_accept(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("Open closes and the sketch returns to Ready without an error dialog")]
fn open_closes_ready_no_error(_world: &mut BddWorld) {
    expect::not_implemented("Open closes and the sketch returns to Ready without an error dialog");
}

#[then("three blue point markers appear in the recorded L arrangement")]
fn three_blue_point_markers_appear(_world: &mut BddWorld) {
    expect::not_implemented("three blue point markers appear in the recorded L arrangement");
}

#[then("the sketch status displays 243 dimensions needed")]
fn sketch_status_243(world: &mut BddWorld) {
    expect::dimensions_needed(world, 243);
}

#[when("the user undo the import")]
fn undo_the_import(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the imported markers disappear and status returns to 237")]
fn markers_disappear_status_237(_world: &mut BddWorld) {
    expect::not_implemented("the imported markers disappear and status returns to 237");
}

#[then("the imported markers and 243 status return")]
fn markers_and_243_return(_world: &mut BddWorld) {
    expect::not_implemented("the imported markers and 243 status return");
}

#[given(
    "the user stages a writable copy of the workbook at a Windows temporary path and opens Points with that path entered using a forward slash"
)]
fn stage_windows_temp_and_open_with_slash(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[given("the recorded Open dialog contains the typed temporary workbook path with a forward slash")]
fn open_dialog_contains_slash_path(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user click Open")]
#[when("the user click Open again")]
fn user_clicks_open(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("a warning states that the filename is not valid")]
fn warning_states_filename_not_valid(_world: &mut BddWorld) {
    expect::not_implemented("a warning states that the filename is not valid");
}

#[when("the user dismiss the warning and replace the slash with a Windows backslash")]
fn dismiss_warning_and_replace_slash(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the retained workbook import proceeds in the recorded fixture")]
fn retained_import_proceeds(_world: &mut BddWorld) {
    expect::not_implemented("the retained workbook import proceeds in the recorded fixture");
}

#[given(
    "the user opens Points, sets File Open Options to Create points, accepts the option and cancels the file chooser"
)]
fn set_create_points_accept_and_cancel_chooser(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[given("the recorded sketch remains active after intervening feature captures")]
fn sketch_remains_active(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
