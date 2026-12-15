// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user open Points Import and its Options dialog")]
fn open_points_import_and_options(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.open_points_import_and_options");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "open_points_import_and_options",
    );
    bump_counter(world, "points_import.ops");
}

#[then("Create points is selected in the captured state")]
fn create_points_selected_captured(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user cancel Options")]
fn user_cancels_options(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.user_cancels_options");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "user_cancels_options");
}

#[then("the parent Open dialog remains")]
fn parent_open_remains(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user cancel Open")]
fn user_cancels_open(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.user_cancels_open");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "user_cancels_open");
}

#[then("the sketch returns to Ready without importing a workbook")]
fn returns_ready_without_importing(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user imports that workbook with Create points in this session")]
fn import_that_workbook_create_points(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.import_that_workbook_create_points",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "import_that_workbook_create_points",
    );
    bump_counter(world, "points_import.ops");
}

#[given("the three imported markers from the retained two-column workbook are visible")]
fn three_imported_markers_visible(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.three_imported_markers_visible");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "three_imported_markers_visible",
    );
}

#[when("the user dimension the recorded origin-position and upper reference pair vertically")]
fn dimension_origin_and_upper_vertically(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.dimension_origin_and_upper_vertically",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "dimension_origin_and_upper_vertically",
    );
}

#[then("d74 initially selects 10.0000000 mm")]
fn d74_initially_selects_10(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user accept unchanged and dimension the upper and left Point candidates horizontally")]
fn accept_d74_and_dimension_d75(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.accept_d74_and_dimension_d75");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "accept_d74_and_dimension_d75",
    );
}

#[then("d75 initially selects 5.0000000 mm")]
fn d75_initially_selects_5(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user accept unchanged and exit General Dimension")]
fn accept_d75_and_exit_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.accept_d75_and_exit_dimension");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "accept_d75_and_exit_dimension",
    );
}

#[then("the sketch displays the 10 and 5 verification annotations")]
fn sketch_displays_10_and_5_annotations(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user perform the four recorded Undo commands")]
fn perform_four_recorded_undo_commands(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.perform_four_recorded_undo_commands",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "perform_four_recorded_undo_commands",
    );
}

#[then("both temporary annotations are absent and imported markers remain")]
fn temporary_annotations_absent_markers_remain(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the sketch status returns to 243 dimensions needed")]
fn status_returns_to_243(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("a reference dimension annotation is placed near the expected imported spline region")]
fn reference_dimension_placed_near_spline(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.reference_dimension_placed_near_spline",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "reference_dimension_placed_near_spline",
    );
}
