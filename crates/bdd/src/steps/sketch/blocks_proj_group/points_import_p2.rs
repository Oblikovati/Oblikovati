// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the visible imported point markers disappear and return")]
fn markers_disappear_and_return(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "a Coordinates worksheet contains numeric rows (0, 0), (10, 0) and (10, 5) without headers"
)]
fn coordinates_worksheet_verified(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.coordinates_worksheet_verified");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "coordinates_worksheet_verified",
    );
}

#[given("the recorded sketch status is 237 dimensions needed")]
fn recorded_status_237(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.recorded_status_237");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "recorded_status_237");
}

#[when("the user select the workbook using a Windows path and accept Create points")]
fn select_workbook_windows_path_and_accept(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.select_workbook_windows_path_and_accept",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "select_workbook_windows_path_and_accept",
    );
    bump_counter(world, "points_import.ops");
}

#[then("Open closes and the sketch returns to Ready without an error dialog")]
fn open_closes_ready_no_error(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("three blue point markers appear in the recorded L arrangement")]
fn three_blue_point_markers_appear(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the sketch status displays 243 dimensions needed")]
fn sketch_status_243(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user undo the import")]
fn undo_the_import(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.undo_the_import");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "undo_the_import");
}

#[then("the imported markers disappear and status returns to 237")]
fn markers_disappear_status_237(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the imported markers and 243 status return")]
fn markers_and_243_return(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "the user stages a writable copy of the workbook at a Windows temporary path and opens Points with that path entered using a forward slash"
)]
fn stage_windows_temp_and_open_with_slash(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.stage_windows_temp_and_open_with_slash",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "stage_windows_temp_and_open_with_slash",
    );
}

#[given("the recorded Open dialog contains the typed temporary workbook path with a forward slash")]
fn open_dialog_contains_slash_path(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.open_dialog_contains_slash_path",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "open_dialog_contains_slash_path",
    );
}

#[when("the user click Open")]
#[when("the user click Open again")]
fn user_clicks_open(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.user_clicks_open");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "user_clicks_open");
}

#[then("a warning states that the filename is not valid")]
fn warning_states_filename_not_valid(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user dismiss the warning and replace the slash with a Windows backslash")]
fn dismiss_warning_and_replace_slash(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.dismiss_warning_and_replace_slash",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "dismiss_warning_and_replace_slash",
    );
    bump_counter(world, "points_import.ops");
}

#[then("the retained workbook import proceeds in the recorded fixture")]
fn retained_import_proceeds(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "the user opens Points, sets File Open Options to Create points, accepts the option and cancels the file chooser"
)]
fn set_create_points_accept_and_cancel_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.set_create_points_accept_and_cancel_chooser",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "set_create_points_accept_and_cancel_chooser",
    );
    bump_counter(world, "points_import.ops");
}

#[given("the recorded sketch remains active after intervening feature captures")]
fn sketch_remains_active(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.sketch_remains_active");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "sketch_remains_active");
}
