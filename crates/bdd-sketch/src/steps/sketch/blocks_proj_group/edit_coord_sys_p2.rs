// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `edit-coordinate-system` (#4306).

use super::{
    frame_place::{self, Space},
    frame_tool::{self, START, X_AXIS, Y_AXIS},
    ops,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const MOVED: &str = "edit frame: Sketch3 after OK";
const UP: Space = [0.0, 1.0, 0.0];
const LEFT: Space = [0.0, 0.0, 1.0];

#[then("the rectangle corner formerly at the origin coincides with the solid circular face center")]
#[then("the rectangle corner moves to the circular face center")]
fn rectangle_corner_at_circular_center(world: &mut BddWorld) {
    let before = frame_place::kept(world, START).rectangle()[0];
    frame_place::settles(world, START, false);
    // The rectangle has a corner at the sketch origin, or the check of the corners fails.
    let corner = frame_place::placement(world).rectangle()[0];
    let center = frame_place::round_face(world).0;
    assert!(
        frame_place::is_near(corner, center) && !frame_place::is_near(before, center),
        "corner: expected {center:?}, got {corner:?}, and {before:?} before"
    );
}

#[then("the origin triad returns to its original position and axis directions")]
fn triad_returns_to_original(world: &mut BddWorld) {
    frame_tool::triad_is_kept(world, true);
}

#[when("the user undo and redo the origin relocation")]
fn undo_and_redo_origin(world: &mut BddWorld) {
    frame_place::keep(world, MOVED);
    ops::undo(world);
    frame_place::settles(world, START, true);
    ops::redo(world);
}

#[then("undo restores the original corner position and redo restores the relocated position")]
fn verify_redo_corner(world: &mut BddWorld) {
    // The step before this one waits for the original position between the two keys.
    frame_place::settles(world, MOVED, true);
    frame_place::settles(world, START, false);
}

#[when("the user press Escape before selecting a reference")]
fn press_escape_unchanged(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the triad disappears without a visible placement change")]
fn triad_disappears_unchanged(world: &mut BddWorld) {
    frame_tool::is_closed(world);
    frame_place::settles(world, START, true);
}

/// The fixture has X to the left and Y down in this view, thus the step sets the start.
#[given("the original sketch orientation has X upward and Y leftward")]
fn assert_original_orientation(world: &mut BddWorld) {
    frame_place::align_x(world, "origin/axis/y");
    let axes = frame_place::placement(world).axes;
    let is_there = frame_place::is_near(axes[0], UP) && frame_place::is_near(axes[1], LEFT);
    assert!(is_there, "axes: expected {UP:?} and {LEFT:?}, got {axes:?}");
}

#[when("the user select the X-axis arrow and then Origin > Z Axis in the model browser")]
fn align_x_to_origin_z(world: &mut BddWorld) {
    frame_tool::preview_has(world, [[0, 1], [-1, 0]]);
    frame_tool::click_part(world, X_AXIS);
    frame_tool::choose_origin_axis(world, "Z Axis");
}

#[then("the preview has X leftward and Y downward")]
fn preview_x_left_y_down(world: &mut BddWorld) {
    frame_tool::preview_has(world, [[-1, 0], [0, -1]]);
}

#[when("the user right-click and choose Flip Axis")]
fn flip_axis_menu(world: &mut BddWorld) {
    frame_tool::choose_in_view_menu(world, "Flip Axis");
}

#[then("the preview has X rightward and Y upward")]
fn preview_x_right_y_up(world: &mut BddWorld) {
    frame_tool::preview_has(world, [[1, 0], [0, 1]]);
}

#[then("Sketch3 rotates while the solid circular face stays stationary")]
fn sketch_rotates_solid_stationary(world: &mut BddWorld) {
    sketch_rotates(world);
    frame_place::solid_is_still(world);
}

/// The axes change and the origin does not.
pub(super) fn sketch_rotates(world: &BddWorld) {
    frame_place::settles(world, START, false);
    let (before, now) = (
        frame_place::kept(world, START),
        frame_place::placement(world),
    );
    let is_turned = !frame_place::is_near(before.axes[0], now.axes[0]);
    let has_origin = frame_place::is_near(before.origin, now.origin);
    assert!(is_turned && has_origin, "rotation: {before:?} {now:?}");
}

#[then("the upright rectangle becomes horizontal")]
fn rectangle_becomes_horizontal(world: &mut BddWorld) {
    let size = |place: frame_place::Placement| frame_place::extent(&place.rectangle());
    let before = size(frame_place::kept(world, START));
    let now = size(frame_place::placement(world));
    assert!(
        before[1] > before[2] && now[1] < now[2],
        "height and width: expected upright then horizontal, got {before:?} then {now:?}"
    );
}

#[given("the tracked 6 mm sketch circle has global center (0, 30, 5) mm")]
fn assert_initial_tracked_circle(world: &mut BddWorld) {
    let center = frame_place::placement(world).circle(6.0);
    assert!(
        frame_place::is_near(center, [0.0, 3.0, 0.5]),
        "center: expected (0, 3, 0.5) cm, got {center:?}"
    );
}

#[when("the user select the green Y-axis arrow")]
fn select_green_y_arrow(world: &mut BddWorld) {
    frame_tool::keep_triad(world);
    frame_tool::click_part(world, Y_AXIS);
}

#[then("the prompt requests Edge, WorkAxis or SketchLine")]
fn prompt_requests_axis_reference(world: &mut BddWorld) {
    expect::status(world, &["Edge, WorkAxis or SketchLine"]);
}

#[when("the user expand Origin and choose Y Axis")]
fn expand_origin_choose_y(world: &mut BddWorld) {
    frame_tool::choose_origin_axis(world, "Y Axis");
}

#[then("the triad orientation changes in preview while Sketch3 retains its placement")]
fn preview_triad_changes_sketch_unchanged(world: &mut BddWorld) {
    frame_tool::triad_is_kept(world, false);
    frame_place::settles(world, START, true);
}
