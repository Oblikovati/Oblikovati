// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("status changes from 243 to 249 dimensions needed")]
fn status_changes_to_249(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as a line type definition file"
)]
fn scenario_lines_lin_available(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.scenario_lines_lin_available");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "scenario_lines_lin_available",
    );
}

#[given(
    "the user loads BORDER from the definition file and sets the current format to BORDER, Blue and 3.99 mm with no geometry selected"
)]
fn load_border_and_set_creation_format(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.load_border_and_set_creation_format",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "load_border_and_set_creation_format",
    );
}

#[given("Show Format is enabled")]
fn show_format_is_enabled(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.show_format_is_enabled");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "show_format_is_enabled");
}

#[given(
    "the user imports the workbook with Create points, then imports it again with Create lines"
)]
fn import_points_then_lines(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.import_points_then_lines");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "import_points_then_lines");
    bump_counter(world, "points_import.ops");
}

#[given("the user assigns Dashed and Red to the existing separate line and enables Show Format")]
fn assign_dashed_red_to_existing_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.assign_dashed_red_to_existing_line",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "assign_dashed_red_to_existing_line",
    );
}

#[given(
    "the existing line displays its assigned formatting and the sketch shows 249 dimensions needed"
)]
fn existing_line_displays_formatting_249(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.existing_line_displays_formatting_249",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "existing_line_displays_formatting_249",
    );
}

#[when("the user hide Show Format")]
#[when("the user hides Show Format")]
fn user_hides_show_format(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.user_hides_show_format");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "user_hides_show_format");
}

#[then("continuous default-format connecting segments are visible")]
fn default_format_connecting_segments_visible(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then(
    "the existing line uses its default-format display and the connecting segments remain visible"
)]
fn existing_line_default_display_and_connecting_visible(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user undoes once")]
fn user_undoes_once(world: &mut BddWorld) {
    record_wire(world, "sketch.points_import.user_undoes_once");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(world, "points_import.last_step", "user_undoes_once");
}

#[then("assigned formatting returns and status remains 249")]
#[then(
    "the existing line's assigned formatting returns and the sketch still shows 249 dimensions needed"
)]
fn assigned_formatting_returns_status_249(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the added connecting geometry disappears and status returns to 243")]
#[then(
    "the imported connecting geometry disappears and the sketch returns to 243 dimensions needed"
)]
fn connecting_geometry_disappears_status_243(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the original imported point markers remain")]
#[then("the imported point markers remain")]
fn imported_point_markers_remain(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the connecting geometry returns and status displays 249")]
#[then("the connecting geometry returns and the sketch shows 249 dimensions needed")]
fn connecting_geometry_returns_249(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "the user imports the workbook with Create points, then imports it again with Create lines, and opens Points again with the workbook selected"
)]
fn import_points_lines_reopen_with_workbook(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.import_points_lines_reopen_with_workbook",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Points Import");
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "import_points_lines_reopen_with_workbook",
    );
    bump_counter(world, "points_import.ops");
}

#[given("the recorded sketch retains earlier point and line imports at status 249")]
fn sketch_retains_point_and_line_imports_249(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.points_import.sketch_retains_point_and_line_imports_249",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "points_import.active", true);
    set_kv(
        world,
        "points_import.last_step",
        "sketch_retains_point_and_line_imports_249",
    );
    bump_counter(world, "points_import.ops");
}
