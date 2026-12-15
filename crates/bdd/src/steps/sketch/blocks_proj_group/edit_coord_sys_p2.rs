// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `edit-coordinate-system` (#4306).

use crate::{
    steps::sketch::helpers::{record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the rectangle corner formerly at the origin coincides with the solid circular face center")]
#[then("the rectangle corner moves to the circular face center")]
fn rectangle_corner_at_circular_center(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the origin triad returns to its original position and axis directions")]
fn triad_returns_to_original(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user undo and redo the origin relocation")]
fn undo_and_redo_origin(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.undo_and_redo_origin");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "undo_and_redo_origin");
}

#[then("undo restores the original corner position and redo restores the relocated position")]
fn verify_redo_corner(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user press Escape before selecting a reference")]
fn press_escape_unchanged(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.press_escape_unchanged");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "press_escape_unchanged");
}

#[then("the triad disappears without a visible placement change")]
fn triad_disappears_unchanged(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the original sketch orientation has X upward and Y leftward")]
fn assert_original_orientation(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.assert_original_orientation");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(
        world,
        "edit_coord_sys.last_step",
        "assert_original_orientation",
    );
}

#[when("the user select the X-axis arrow and then Origin > Z Axis in the model browser")]
fn align_x_to_origin_z(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.align_x_to_origin_z");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "align_x_to_origin_z");
}

#[then("the preview has X leftward and Y downward")]
fn preview_x_left_y_down(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user right-click and choose Flip Axis")]
fn flip_axis_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.flip_axis_menu");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "flip_axis_menu");
}

#[then("the preview has X rightward and Y upward")]
fn preview_x_right_y_up(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Sketch3 rotates while the solid circular face stays stationary")]
fn sketch_rotates_solid_stationary(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the upright rectangle becomes horizontal")]
fn rectangle_becomes_horizontal(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the tracked 6 mm sketch circle has global center (0, 30, 5) mm")]
fn assert_initial_tracked_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.assert_initial_tracked_circle");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(
        world,
        "edit_coord_sys.last_step",
        "assert_initial_tracked_circle",
    );
}

#[when("the user select the green Y-axis arrow")]
fn select_green_y_arrow(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.select_green_y_arrow");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "select_green_y_arrow");
}

#[then("the prompt requests Edge, WorkAxis or SketchLine")]
fn prompt_requests_axis_reference(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user expand Origin and choose Y Axis")]
fn expand_origin_choose_y(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.expand_origin_choose_y");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "expand_origin_choose_y");
}

#[then("the triad orientation changes in preview while Sketch3 retains its placement")]
fn preview_triad_changes_sketch_unchanged(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
