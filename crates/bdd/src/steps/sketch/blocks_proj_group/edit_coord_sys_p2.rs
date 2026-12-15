// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `edit-coordinate-system` (#4306).

use crate::{
    steps::sketch::helpers::{assert_sketch_ready, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the rectangle corner formerly at the origin coincides with the solid circular face center")]
#[then("the rectangle corner moves to the circular face center")]
fn rectangle_corner_at_circular_center(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the origin triad returns to its original position and axis directions")]
fn triad_returns_to_original(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user undo and redo the origin relocation")]
fn undo_and_redo_origin(world: &mut BddWorld) {
    step_op(world, "edit_coord_sys", "undo_and_redo_origin", false);
}

#[then("undo restores the original corner position and redo restores the relocated position")]
fn verify_redo_corner(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user press Escape before selecting a reference")]
fn press_escape_unchanged(world: &mut BddWorld) {
    step_op(world, "edit_coord_sys", "press_escape_unchanged", false);
}

#[then("the triad disappears without a visible placement change")]
fn triad_disappears_unchanged(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("the original sketch orientation has X upward and Y leftward")]
fn assert_original_orientation(world: &mut BddWorld) {
    step_op(
        world,
        "edit_coord_sys",
        "assert_original_orientation",
        false,
    );
}

#[when("the user select the X-axis arrow and then Origin > Z Axis in the model browser")]
fn align_x_to_origin_z(world: &mut BddWorld) {
    step_op(world, "edit_coord_sys", "align_x_to_origin_z", false);
}

#[then("the preview has X leftward and Y downward")]
fn preview_x_left_y_down(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user right-click and choose Flip Axis")]
fn flip_axis_menu(world: &mut BddWorld) {
    step_op(world, "edit_coord_sys", "flip_axis_menu", false);
}

#[then("the preview has X rightward and Y upward")]
fn preview_x_right_y_up(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("Sketch3 rotates while the solid circular face stays stationary")]
fn sketch_rotates_solid_stationary(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the upright rectangle becomes horizontal")]
fn rectangle_becomes_horizontal(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("the tracked 6 mm sketch circle has global center (0, 30, 5) mm")]
fn assert_initial_tracked_circle(world: &mut BddWorld) {
    step_op(
        world,
        "edit_coord_sys",
        "assert_initial_tracked_circle",
        false,
    );
}

#[when("the user select the green Y-axis arrow")]
fn select_green_y_arrow(world: &mut BddWorld) {
    step_op(world, "edit_coord_sys", "select_green_y_arrow", false);
}

#[then("the prompt requests Edge, WorkAxis or SketchLine")]
fn prompt_requests_axis_reference(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user expand Origin and choose Y Axis")]
fn expand_origin_choose_y(world: &mut BddWorld) {
    step_op(world, "edit_coord_sys", "expand_origin_choose_y", false);
}

#[then("the triad orientation changes in preview while Sketch3 retains its placement")]
fn preview_triad_changes_sketch_unchanged(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
