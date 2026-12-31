// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use super::{ops, placed_block, points_tool};
use crate::steps::expect;
use crate::steps::shell::live_controls::click;
use crate::steps::sketch::{trace, view_colors};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the visible imported point markers disappear and return")]
fn markers_disappear_and_return(world: &mut BddWorld) {
    trace::came_back(world);
}

#[given(
    "a Coordinates worksheet contains numeric rows (0, 0), (10, 0) and (10, 5) without headers"
)]
fn coordinates_worksheet_verified(world: &mut BddWorld) {
    points_tool::workbook_is_ready(world);
}

#[given("the recorded sketch status is 237 dimensions needed")]
fn recorded_status_237(world: &mut BddWorld) {
    expect::dimensions_needed(world, 237);
}

#[when("the user select the workbook using a Windows path and accept Create points")]
fn select_workbook_windows_path_and_accept(world: &mut BddWorld) {
    points_tool::import(world, points_tool::POINTS);
}

#[then("Open closes and the sketch returns to Ready without an error dialog")]
fn open_closes_ready_no_error(world: &mut BddWorld) {
    points_tool::closed_without_message(world);
}

#[then("three blue point markers appear in the recorded L arrangement")]
fn three_blue_point_markers_appear(world: &mut BddWorld) {
    points_tool::came_in(world, points_tool::POINTS);
    placed_block::places_show(world, &points_tool::PLACES, view_colors::PURPLE);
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
fn markers_disappear_status_237(world: &mut BddWorld) {
    trace::went_away(world);
    expect::dimensions_needed(world, 237);
}

#[then("the imported markers and 243 status return")]
fn markers_and_243_return(world: &mut BddWorld) {
    trace::came_back(world);
    expect::dimensions_needed(world, 243);
}

#[given(
    "the user stages a writable copy of the workbook at a Windows temporary path and opens Points with that path entered using a forward slash"
)]
fn stage_windows_temp_and_open_with_slash(world: &mut BddWorld) {
    points_tool::open_chooser(world);
    points_tool::choose_workbook(world);
}

#[given("the recorded Open dialog contains the typed temporary workbook path with a forward slash")]
fn open_dialog_contains_slash_path(world: &mut BddWorld) {
    points_tool::name_has_slash(world);
}

#[when("the user click Open")]
#[when("the user click Open again")]
fn user_clicks_open(world: &mut BddWorld) {
    click(world, "button", "Open");
}

#[then("a warning states that the filename is not valid")]
fn warning_states_filename_not_valid(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["file name is not valid"]);
}

#[when("the user dismiss the warning and replace the slash with a Windows backslash")]
fn dismiss_warning_and_replace_slash(world: &mut BddWorld) {
    click(world, "button", "OK");
    points_tool::replace_slashes(world);
}

#[then("the retained workbook import proceeds in the recorded fixture")]
fn retained_import_proceeds(world: &mut BddWorld) {
    points_tool::came_in(world, points_tool::POINTS);
}

#[given(
    "the user opens Points, sets File Open Options to Create points, accepts the option and cancels the file chooser"
)]
fn set_create_points_accept_and_cancel_chooser(world: &mut BddWorld) {
    points_tool::open_chooser(world);
    points_tool::open_options(world);
    points_tool::choose_form(world, points_tool::POINTS);
    points_tool::leave_options(world, "OK");
    points_tool::cancel_file(world);
}

#[given("the recorded sketch remains active after intervening feature captures")]
fn sketch_remains_active(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}
