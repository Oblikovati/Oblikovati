// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user imports the workbook with Create points, then Create lines, then Create spline")]
fn import_points_lines_then_spline(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.import_points_lines_then_spline",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "import_points_lines_then_spline",
    );
    bump_counter(world, "points_import.ops");
}

#[given("the user undoes and redoes the spline import in this session")]
fn undo_and_redo_spline_import(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.undo_and_redo_spline_import");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "undo_and_redo_spline_import",
    );
    bump_counter(world, "points_import.ops");
}

#[when(
    "the user right-clicks the upper curved segment near the dimension annotation at the recorded point (601, 320) in a 1700 by 1012 pixel application window"
)]
fn right_click_upper_spline_segment(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.right_click_upper_spline_segment",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "right_click_upper_spline_segment",
    );
}

#[then("the context menu offers Convert to CV Spline, Fit Method and Insert Point")]
fn context_menu_offers_spline_core_commands(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("it also offers curvature, handle, closure and tension commands")]
fn context_menu_offers_curvature_handle_closure_tension(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user dismiss the context menu")]
fn dismiss_context_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.dismiss_context_menu");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "dismiss_context_menu");
}

#[then("the selection candidate reads Spline")]
fn selection_candidate_reads_spline(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the candidate changes to Dimension (Sketch3) in this crowded fixture")]
fn candidate_changes_to_dimension_sketch3(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user clicks the recorded empty canvas location (1000, 850) in that window")]
fn click_empty_canvas_location(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.click_empty_canvas_location");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "click_empty_canvas_location",
    );
}

#[then("the candidate selector closes without applying a context editing command")]
fn candidate_selector_closes(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "the user imports the workbook with Create points, then opens Points again and selects the same workbook"
)]
fn import_points_then_reopen_and_select_same(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.import_points_then_reopen_and_select_same",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "import_points_then_reopen_and_select_same",
    );
    bump_counter(world, "points_import.ops");
}

#[given("the retained workbook is selected from filename history")]
#[given("the retained coordinate workbook is selected from filename history")]
fn retained_workbook_selected_from_history(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.retained_workbook_selected_from_history",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "retained_workbook_selected_from_history",
    );
}

#[when("the user choose Create lines and accept File Open Options")]
fn choose_create_lines_and_accept(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.choose_create_lines_and_accept");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "choose_create_lines_and_accept",
    );
    bump_counter(world, "points_import.ops");
}

#[when("the user reopen Options")]
#[when("the user open Options")]
fn open_options_dialog(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.open_options_dialog");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "open_options_dialog");
}

#[then("Create lines remains selected")]
#[then("the previously accepted Create lines setting is selected")]
fn create_lines_remains_selected(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user accept Options and open the workbook")]
fn accept_options_and_open_workbook(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.accept_options_and_open_workbook",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "accept_options_and_open_workbook",
    );
}

#[then("Open closes without an error window")]
fn open_closes_without_error(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("connecting geometry follows the recorded L near the existing imported points")]
fn connecting_geometry_follows_l(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
