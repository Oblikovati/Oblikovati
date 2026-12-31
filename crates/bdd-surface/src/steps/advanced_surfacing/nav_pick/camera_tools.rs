// SPDX-License-Identifier: GPL-2.0-only
//! Track, Dolly, Tumble, Twist, Yaw/Pitch and Azimuth/Elevation in the live window. Each step uses
//! the tool, and each check reads the camera or the picture (#4405).

use crate::{
    input_actions::{HeldDrag, KEYSYM_ALT_L, KEYSYM_SHIFT_L},
    steps::{
        advanced_surfacing::{
            audit::{
                collections::body_box,
                notes::{recall, remember},
            },
            drawn_marks::{drawn_columns, view_area},
            geometry_probe::Point3,
            shared::{add_named_feature, ensure_part_doc, exec_cmd, start_named_tool, submit_line},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{PERSPECTIVE_PROJECTION, Point, Vector},
    wire::{CameraView, SetCameraArgs},
};
use serde_json::json;

const CAMERA: &str = "camera-before";
const COLUMNS: &str = "columns-before";
const CUBE: &str = "Cube";
const EYE: Point3 = [0.0, 0.0, 60.0];
/// The least distance in cm between the eye and the center of interest.
const LEAST_CM: f64 = 0.001;
/// Length in pixels of a drag that turns the camera.
const DRAG_PX: i16 = 120;
const DEGREES_PER_PX: f64 = 0.25;
/// Degrees that a camera can differ, because a drag has complete pixels.
const SAME_DEGREES: f64 = 0.5;
/// The tool that moves a body of a part.
const MOVE: &str = "Move Bodies";

/// The eye, the center of interest, and the up vector.
type Pose = [Point3; 3];

fn camera(world: &BddWorld) -> CameraView {
    let client = world.client().expect("wire client");
    client.view().camera().expect("view.camera")
}

fn pose(world: &BddWorld) -> Pose {
    let CameraView {
        eye, target, up, ..
    } = camera(world);
    [
        [eye.x, eye.y, eye.z],
        [target.x, target.y, target.z],
        [up.x, up.y, up.z],
    ]
}

fn look_from(world: &BddWorld, [x, y, z]: Point3) {
    let args = SetCameraArgs {
        document: 0,
        eye: Point { x, y, z },
        target: Point::default(),
        up: Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        fov: std::f64::consts::FRAC_PI_4,
        projection: PERSPECTIVE_PROJECTION,
    };
    let client = world.client().expect("wire client");
    let set = client.view().set_camera(&args);
    set.unwrap_or_else(|e| panic!("view.setCamera({args:?}): {e}"));
}

fn keep_camera(world: &mut BddWorld) {
    let pose = pose(world).concat();
    remember(world, CAMERA, &pose);
}

fn kept_camera(world: &BddWorld) -> Pose {
    let kept = recall(world, CAMERA);
    std::array::from_fn(|part| std::array::from_fn(|axis| kept[3 * part + axis]))
}

fn minus(a: Point3, b: Point3) -> Point3 {
    std::array::from_fn(|axis| a[axis] - b[axis])
}

fn length(value: Point3) -> f64 {
    value.iter().map(|part| part * part).sum::<f64>().sqrt()
}

/// The angle about the vertical direction from +X, counter-clockwise from above, and the angle from
/// the horizontal plane, in degrees.
fn angles([x, y, z]: Point3) -> [f64; 2] {
    [(-z).atan2(x), y.atan2(x.hypot(z))].map(f64::to_degrees)
}

fn assert_near(what: &str, found: &[f64], expected: &[f64], most: f64) {
    let mut pairs = found.iter().zip(expected);
    let is_near = pairs.all(|(a, b)| (a - b).abs() <= most);
    assert!(is_near, "{what}: expected {expected:?}, got {found:?}");
}

/// The camera looks at the front of a cube, and the picture shows the cube in the middle.
fn show_cube(world: &mut BddWorld) {
    let size = "10 cm";
    let sizes = json!({ "sizeX": size, "sizeY": size, "sizeZ": size });
    add_named_feature(world, "freeformBox", sizes, CUBE);
    look_from(world, EYE);
    keep_camera(world);
    let columns = drawn_columns(world).map(|column| column as f64);
    remember(world, COLUMNS, &columns);
}

#[given(
    regex = r"^a (?:cube in the centre of the view|cube occupying a quarter of the view|perspective view of a cube)$"
)]
fn given_cube(world: &mut BddWorld) {
    ensure_part_doc(world);
    show_cube(world);
}

#[given(regex = r"^a perspective view(?: with a level horizon)?$")]
fn given_perspective_view(world: &mut BddWorld) {
    ensure_part_doc(world);
    look_from(world, [20.0, 15.0, 30.0]);
    keep_camera(world);
}

#[given("the eye is 1 mm from the COI")]
fn given_eye_near(world: &mut BddWorld) {
    ensure_part_doc(world);
    look_from(world, [0.0, 0.0, 0.1]);
    keep_camera(world);
}

#[given("the Top window is active")]
fn given_top_window(world: &mut BddWorld) {
    ensure_part_doc(world);
    exec_cmd(world, "View.Top");
    keep_camera(world);
}

#[given("the Move tool is active")]
fn given_move_active(world: &mut BddWorld) {
    show_cube(world);
    exec_cmd(world, "Modify.MoveBodies");
    expect::panel_open(world, &[MOVE], true);
}

/// Start `tool` and type its numbers in the Command Window.
fn type_in(world: &mut BddWorld, tool: &str, numbers: &str) {
    start_named_tool(world, tool);
    submit_line(world, numbers);
}

#[when("I track the view to the right")]
fn when_track_right(world: &mut BddWorld) {
    type_in(world, "Track", "20 0");
}

fn middle_of_view(world: &BddWorld) -> [i16; 2] {
    let [left, top, width, height] = view_area(world);
    [left + width / 2, top + height / 2]
}

#[when("I track the view with Alt+Shift+Middle")]
fn when_track_with_keys(world: &mut BddWorld) {
    let from = middle_of_view(world);
    let to = [from[0] + DRAG_PX, from[1]];
    let held = HeldDrag {
        button: 2,
        keys: &[KEYSYM_ALT_L, KEYSYM_SHIFT_L],
    };
    let dragged = world.drag_with(held, from, to);
    dragged.unwrap_or_else(|e| panic!("drag {held:?} from {from:?} to {to:?}: {e}"));
}

/// The number is the factor for the distance of the eye.
#[when("I dolly in")]
fn when_dolly_in(world: &mut BddWorld) {
    type_in(world, "Dolly", "0.5");
}

#[when("I dolly in further")]
fn when_dolly_in_further(world: &mut BddWorld) {
    type_in(world, "Dolly", "0.001");
}

#[when(regex = r"^I tumble(?: the view by dragging horizontally)?$")]
fn when_tumble(world: &mut BddWorld) {
    start_named_tool(world, "Tumble");
    let from = middle_of_view(world);
    let to = [from[0] + DRAG_PX, from[1]];
    let dragged = world.drag_between(from, to, 8);
    dragged.unwrap_or_else(|e| panic!("drag from {from:?} to {to:?}: {e}"));
}

/// Only a perspective view has a twist, and a new part has an orthographic one.
#[when(regex = r"^I (?:twist the view by 15 degrees|type twist 15)$")]
fn when_twist(world: &mut BddWorld) {
    given_perspective_view(world);
    submit_line(world, "twist 15");
}

#[when(regex = r"^I yaw (?:the camera )?10 degrees$")]
fn when_yaw(world: &mut BddWorld) {
    given_perspective_view(world);
    type_in(world, "Yaw/Pitch", "10");
}

#[when(
    regex = r#"^I (?:set azimuth 30 and elevation 20 degrees|type "30 20" at the azimuth/elevation prompt)$"#
)]
fn when_type_angles(world: &mut BddWorld) {
    given_perspective_view(world);
    type_in(world, "Azimuth/Elevation", "30 20");
}

/// The camera moved to the right by 20 mm.
#[then("the cube moves left in the window and its apparent size is unchanged")]
fn then_cube_moves_left(world: &mut BddWorld) {
    let [eye, target, _] = pose(world);
    assert_near("eye", &eye, &[2.0, 0.0, EYE[2]], 1e-6);
    assert_near("center of interest", &target, &[2.0, 0.0, 0.0], 1e-6);
    let before = recall(world, COLUMNS);
    let after = drawn_columns(world).map(|column| column as f64);
    assert!(after[0] < before[0] - 10.0, "from {before:?} to {after:?}");
    let widths = [&before[..], &after[..]].map(|columns| columns[1] - columns[0]);
    assert_near("width of the cube", &widths[1..], &widths[..1], 2.0);
}

#[then("Move is still active afterwards")]
fn then_move_is_active(world: &mut BddWorld) {
    expect::panel_open(world, &[MOVE], true);
    let ([eye, target, _], [from, to, _]) = (pose(world), kept_camera(world));
    let shift = minus(eye, from);
    // The picture follows the pointer to the right, thus the camera goes to the left.
    assert!(
        shift[0] < -0.5,
        "expected a track to the left, got {shift:?}"
    );
    assert_near("center of interest", &minus(target, to), &shift, 1e-6);
}

#[then("the cube appears larger and perspective distortion increases")]
fn then_cube_is_larger(world: &mut BddWorld) {
    let ([eye, target, _], [from, to, _]) = (pose(world), kept_camera(world));
    assert_near("center of interest", &target, &to, 1e-6);
    let distances = [minus(from, to), minus(eye, target)].map(length);
    let before = recall(world, COLUMNS);
    let after = drawn_columns(world);
    let growth = (after[1] - after[0]) as f64 / (before[1] - before[0]);
    // A part in front of the center of interest grows more than the center, and the front of the
    // cube grows most. Without more distortion, all parts would grow the same.
    let [_, [_, _, front]] = body_box(world, CUBE);
    let growth_at = |depth: f64| (distances[0] - depth) / (distances[1] - depth);
    let limits = [0.0, front - target[2]].map(growth_at);
    assert!(
        limits[1] > limits[0] && growth > limits[0] && growth <= limits[1],
        "expected a growth between {limits:?}, got {growth}"
    );
}

#[then("the eye stops 0.01 mm from the COI")]
fn then_eye_stops(world: &mut BddWorld) {
    let [eye, target, _] = pose(world);
    let distance = length(minus(eye, target));
    assert_near("distance in cm", &[distance], &[LEAST_CM], 1e-9);
}

#[then("the camera revolves around the centre of interest and the cube is seen from a new side")]
fn then_camera_revolves(world: &mut BddWorld) {
    let ([eye, target, _], [from, to, _]) = (pose(world), kept_camera(world));
    assert_near("center of interest", &target, &to, 1e-6);
    let [before, after] = [minus(from, to), minus(eye, target)];
    assert_near("distance", &[length(after)], &[length(before)], 1e-6);
    let mut expected = angles(before);
    expected[0] += f64::from(DRAG_PX) * DEGREES_PER_PX;
    assert_near("angles", &angles(after), &expected, SAME_DEGREES);
}

#[then(
    regex = r"^(?:the camera looks at the centre of interest from those angles|the eye is at azimuth 30 and elevation 20 about the COI)$"
)]
fn then_eye_is_at_angles(world: &mut BddWorld) {
    let ([eye, target, _], [from, to, _]) = (pose(world), kept_camera(world));
    assert_near("center of interest", &target, &to, 1e-6);
    let [before, after] = [minus(from, to), minus(eye, target)];
    assert_near("angles", &angles(after), &[30.0, 20.0], 1e-6);
    assert_near("distance", &[length(after)], &[length(before)], 1e-6);
}

/// The view turns to the right, which is clockwise from above.
#[then(
    regex = r"^(?:the view direction turns 10 degrees horizontally while the camera stays in place|the eye position is unchanged and the COI rotates about it)$"
)]
fn then_view_turns(world: &mut BddWorld) {
    let ([eye, target, _], [from, to, _]) = (pose(world), kept_camera(world));
    assert_near("eye", &eye, &from, 1e-6);
    let [before, after] = [minus(to, from), minus(target, eye)];
    let [azimuth, elevation] = angles(before);
    let expected = [azimuth - 10.0, elevation];
    assert_near("angles", &angles(after), &expected, 1e-6);
    assert_near("distance", &[length(after)], &[length(before)], 1e-6);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_angle_from_x_increases_counter_clockwise_from_above() {
        assert_near("+X", &angles([1.0, 0.0, 0.0]), &[0.0, 0.0], 1e-12);
        assert_near("-Z", &angles([0.0, 0.0, -2.0]), &[90.0, 0.0], 1e-12);
        assert_near("up", &angles([1.0, 1.0, 0.0]), &[0.0, 45.0], 1e-12);
    }
}
