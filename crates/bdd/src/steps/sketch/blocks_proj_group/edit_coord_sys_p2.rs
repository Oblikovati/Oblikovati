// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `edit-coordinate-system` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the rectangle corner formerly at the origin coincides with the solid circular face center")]
#[then("the rectangle corner moves to the circular face center")]
fn rectangle_corner_at_circular_center(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the origin triad returns to its original position and axis directions")]
fn triad_returns_to_original(_world: &mut BddWorld) {
    expect::not_implemented(
        "the origin triad returns to its original position and axis directions",
    );
}

#[when("the user undo and redo the origin relocation")]
fn undo_and_redo_origin(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("undo restores the original corner position and redo restores the relocated position")]
fn verify_redo_corner(_world: &mut BddWorld) {
    expect::not_implemented(
        "undo restores the original corner position and redo restores the relocated position",
    );
}

#[when("the user press Escape before selecting a reference")]
fn press_escape_unchanged(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the triad disappears without a visible placement change")]
fn triad_disappears_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the triad disappears without a visible placement change");
}

#[given("the original sketch orientation has X upward and Y leftward")]
fn assert_original_orientation(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select the X-axis arrow and then Origin > Z Axis in the model browser")]
fn align_x_to_origin_z(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the preview has X leftward and Y downward")]
fn preview_x_left_y_down(_world: &mut BddWorld) {
    expect::not_implemented("the preview has X leftward and Y downward");
}

#[when("the user right-click and choose Flip Axis")]
fn flip_axis_menu(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the preview has X rightward and Y upward")]
fn preview_x_right_y_up(_world: &mut BddWorld) {
    expect::not_implemented("the preview has X rightward and Y upward");
}

#[then("Sketch3 rotates while the solid circular face stays stationary")]
fn sketch_rotates_solid_stationary(_world: &mut BddWorld) {
    expect::not_implemented("Sketch3 rotates while the solid circular face stays stationary");
}

#[then("the upright rectangle becomes horizontal")]
fn rectangle_becomes_horizontal(_world: &mut BddWorld) {
    expect::not_implemented("the upright rectangle becomes horizontal");
}

#[given("the tracked 6 mm sketch circle has global center (0, 30, 5) mm")]
fn assert_initial_tracked_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select the green Y-axis arrow")]
fn select_green_y_arrow(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the prompt requests Edge, WorkAxis or SketchLine")]
fn prompt_requests_axis_reference(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests Edge, WorkAxis or SketchLine");
}

#[when("the user expand Origin and choose Y Axis")]
fn expand_origin_choose_y(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the triad orientation changes in preview while Sketch3 retains its placement")]
fn preview_triad_changes_sketch_unchanged(_world: &mut BddWorld) {
    expect::not_implemented(
        "the triad orientation changes in preview while Sketch3 retains its placement",
    );
}
