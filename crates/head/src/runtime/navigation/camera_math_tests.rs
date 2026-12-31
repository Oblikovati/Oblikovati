// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const EXTENT: [u32; 2] = [800, 600];

fn front() -> CameraState {
    CameraState {
        eye: [0.0, 0.0, 10.0],
        target: [0.0; 3],
        up: [0.0, 1.0, 0.0],
        ..CameraState::default()
    }
}

fn assert_close(actual: Vector, expected: Vector) {
    for (a, e) in actual.into_iter().zip(expected) {
        assert!(
            (a - e).abs() < 1e-9,
            "actual {actual:?}, expected {expected:?}"
        );
    }
}

/// Pixel of a model point in the plane of the target.
fn pixel_of(camera: &CameraState, point: Vector) -> [f64; 2] {
    let frame = ViewFrame::of(camera).unwrap();
    let offset = difference(point, camera.target);
    let scale = units_per_pixel(camera, EXTENT);
    [
        400.0 + dot(offset, frame.right) / scale,
        300.0 - dot(offset, frame.up) / scale,
    ]
}

#[test]
fn front_view_has_x_right_and_y_up() {
    let frame = ViewFrame::of(&front()).unwrap();
    assert_close(frame.right, [1.0, 0.0, 0.0]);
    assert_close(frame.up, [0.0, 1.0, 0.0]);
    assert_eq!(frame.axes().toward, [0.0, 0.0, 1.0]);
}

#[test]
fn a_camera_without_a_direction_does_not_move() {
    let broken = CameraState {
        eye: [0.0; 3],
        ..front()
    };
    assert!(ViewFrame::of(&broken).is_none());
    assert_eq!(panned(&broken, [5.0, 5.0], EXTENT), broken);
    assert_eq!(orbited(&broken, 1.0, 1.0), broken);
    assert_eq!(rolled(&broken, 1.0), broken);
    assert_eq!(zoomed(&broken, 0.5, None, EXTENT), broken);
    assert_eq!(zoomed(&front(), 0.0, None, EXTENT), front());
}

#[test]
fn pan_moves_the_model_with_the_pointer() {
    let before = pixel_of(&front(), [1.0, 2.0, 0.0]);
    let after = pixel_of(&panned(&front(), [30.0, -20.0], EXTENT), [1.0, 2.0, 0.0]);
    assert!(
        (after[0] - before[0] - 30.0).abs() < 1e-6,
        "{before:?} {after:?}"
    );
    assert!(
        (after[1] - before[1] + 20.0).abs() < 1e-6,
        "{before:?} {after:?}"
    );
}

#[test]
fn zoom_keeps_the_point_below_the_pointer() {
    let point = [1.0, -1.0, 0.0];
    let before = pixel_of(&front(), point);
    // The anchor is a whole pixel, thus put the point there first.
    let anchor = before.map(|value| value.round() as i32);
    let shift = [0, 1].map(|axis| f64::from(anchor[axis]) - before[axis]);
    let zoom = zoomed(&front(), 0.5, Some(anchor.map(f64::from)), EXTENT);
    let after = pixel_of(&zoom, point);
    for axis in 0..2 {
        let expected = f64::from(anchor[axis]) - 2.0 * shift[axis];
        assert!(
            (after[axis] - expected).abs() < 1e-6,
            "{after:?} {expected}"
        );
    }
    assert!((zoom.frustum_bounds().0 / front().frustum_bounds().0 - 0.5).abs() < 1e-9);
}

#[test]
fn orbit_turns_the_eye_and_the_opposite_step_restores_it() {
    let quarter = std::f64::consts::FRAC_PI_2;
    assert_close(orbited(&front(), quarter, 0.0).eye, [10.0, 0.0, 0.0]);
    // A drag upward (negative pitch) puts the eye above the model.
    let above = orbited(&front(), 0.0, -quarter);
    assert_close(above.eye, [0.0, 10.0, 0.0]);
    assert_close(above.up, [0.0, 0.0, -1.0]);
    let back = orbited(&orbited(&front(), 0.4, 0.0), -0.4, 0.0);
    assert_close(back.eye, front().eye);
}

#[test]
fn roll_turns_the_picture_only() {
    let turned = rolled(&front(), std::f64::consts::FRAC_PI_2);
    assert_close(turned.eye, front().eye);
    assert_close(turned.up, [1.0, 0.0, 0.0]);
}

#[test]
fn the_cube_faces_look_along_the_model_axes() {
    let eye = |command| oriented(&front(), command);
    assert_close(
        eye(GuiOrientCommand::Face(GuiCubeFace::Right)).eye,
        [10.0, 0.0, 0.0],
    );
    let top = eye(GuiOrientCommand::Face(GuiCubeFace::Top));
    assert_close(top.eye, [0.0, 10.0, 0.0]);
    assert_close(top.up, [0.0, 0.0, -1.0]);
    let bottom = eye(GuiOrientCommand::Face(GuiCubeFace::Bottom));
    assert_close(bottom.up, [0.0, 0.0, 1.0]);
}

#[test]
fn steps_rolls_corners_and_bevels_keep_the_distance() {
    let turn = |command| oriented(&front(), command);
    assert_close(
        turn(GuiOrientCommand::Step(GuiViewStep::Right)).eye,
        [10.0, 0.0, 0.0],
    );
    assert_close(
        turn(GuiOrientCommand::Step(GuiViewStep::Left)).eye,
        [-10.0, 0.0, 0.0],
    );
    assert_close(
        turn(GuiOrientCommand::Step(GuiViewStep::Up)).eye,
        [0.0, 10.0, 0.0],
    );
    assert_close(
        turn(GuiOrientCommand::Step(GuiViewStep::Down)).eye,
        [0.0, -10.0, 0.0],
    );
    assert_close(
        turn(GuiOrientCommand::Roll { clockwise: true }).up,
        [-1.0, 0.0, 0.0],
    );
    assert_close(
        turn(GuiOrientCommand::Roll { clockwise: false }).up,
        [1.0, 0.0, 0.0],
    );
    let part = 10.0 / 3.0_f64.sqrt();
    let corner = GuiOrientCommand::Corner {
        right: true,
        up: false,
    };
    assert_close(turn(corner).eye, [part, -part, part]);
    assert_close(turn(GuiOrientCommand::Bevel([1, 1, 1])).eye, [part; 3]);
}

#[test]
fn a_framed_box_is_centred_in_the_free_area() {
    let corners = [[-1.0, -1.0, -1.0], [3.0, 1.0, 1.0]];
    let area = [200, 100, 600, 500];
    let fit = framed(&front(), corners.into_iter(), area, EXTENT, 0.8).unwrap();
    let [left, right] = [[-1.0, 0.0, 0.0], [3.0, 0.0, 0.0]].map(|point| pixel_of(&fit, point));
    assert!(
        (right[0] - left[0] - 320.0).abs() < 1e-6,
        "{left:?} {right:?}"
    );
    assert!(
        (left[0] + right[0] - 800.0).abs() < 1e-6,
        "{left:?} {right:?}"
    );
    assert!((left[1] - 300.0).abs() < 1e-6, "{left:?}");
}

#[test]
fn an_empty_scene_has_no_frame_and_one_point_keeps_the_scale() {
    assert!(framed(&front(), std::iter::empty(), [0, 0, 800, 600], EXTENT, 0.9).is_none());
    let point = [5.0, 6.0, 7.0];
    let fit = framed(&front(), [point].into_iter(), [0, 0, 800, 600], EXTENT, 0.9).unwrap();
    assert_close(fit.target, point);
    assert!((fit.frustum_bounds().0 - front().frustum_bounds().0).abs() < 1e-9);
}
