// SPDX-License-Identifier: GPL-2.0-only
use crate::{ViewportCamera, ViewportPlaneFrame};

fn plane(x_axis: [f64; 3], y_axis: [f64; 3]) -> ViewportPlaneFrame {
    ViewportPlaneFrame::new([0.; 3], x_axis, y_axis).unwrap()
}

#[test]
fn planar_reference_uses_its_y_axis_and_preserves_the_viewer_side() {
    let plane = ViewportPlaneFrame::new([2., 3., 4.], [0., 1., 0.], [0., 0., 1.]).unwrap();
    let camera = ViewportCamera {
        eye: [-8., 3., 4.],
        target: [2., 3., 4.],
        ..Default::default()
    };
    let result = camera.facing_planar_reference(plane).unwrap();
    assert_eq!(result.eye, [-8., 3., 4.]);
    assert_eq!(result.target, [2., 3., 4.]);
    assert_eq!(result.up, [0., 0., 1.]);
}

#[test]
fn a_perspective_view_shows_the_same_height_at_the_target() {
    let camera = ViewportCamera::default();
    let half_angle = (camera.perspective_field_of_view() / 2.).to_radians();
    let shown = 2. * 20. * half_angle.tan();
    assert!((shown - camera.scale).abs() < 1e-9, "height {shown}");
}

#[test]
fn facing_preserves_viewer_side_distance_scale_and_projection() {
    let plane = ViewportPlaneFrame::new([2., 3., 4.], [1., 0., 0.], [0., 0., 1.]).unwrap();
    let front = ViewportCamera {
        eye: [2., -7., 4.],
        target: [2., 3., 4.],
        up: [0., 0., 1.],
        ..Default::default()
    };
    let back = ViewportCamera {
        eye: [2., 13., 4.],
        ..front
    };
    for camera in [front, back] {
        let facing = camera.facing_sketch(plane).unwrap();
        assert_eq!(facing.eye, camera.eye);
        assert_eq!(facing.target, [2., 3., 4.]);
        assert_eq!(facing.up, [0., 0., 1.]);
        assert_eq!(
            (facing.scale, facing.near, facing.far),
            (camera.scale, camera.near, camera.far)
        );
    }
}

#[test]
fn model_y_stays_up_when_the_sketch_plane_holds_it() {
    let right = ViewportCamera::default()
        .facing_sketch(plane([0., 1., 0.], [0., 0., 1.]))
        .unwrap();
    assert_eq!(right.up, [0., 1., 0.]);
    let top = ViewportCamera::default()
        .facing_sketch(plane([1., 0., 0.], [0., 0., -1.]))
        .unwrap();
    assert_eq!(top.up, [0., 0., -1.]);
    assert_eq!(top.eye, [0., 20., 0.]);
    let front = ViewportCamera::default()
        .facing_sketch(plane([1., 0., 0.], [0., 1., 0.]))
        .unwrap();
    assert_eq!(front.up, [0., 1., 0.]);
}

#[test]
fn facing_retains_go_small_distance_policy_and_refuses_overflow() {
    let camera = ViewportCamera {
        eye: [0., 0., 1e-4],
        ..Default::default()
    };
    assert_eq!(
        camera
            .facing_sketch(plane([1., 0., 0.], [0., 1., 0.]))
            .unwrap()
            .eye,
        [0., 0., 1.]
    );
    let invalid = ViewportCamera {
        eye: [f64::NAN; 3],
        ..camera
    };
    assert!(
        invalid
            .facing_sketch(plane([1., 0., 0.], [0., 1., 0.]))
            .is_err()
    );
    let plane = ViewportPlaneFrame::new([f64::MAX; 3], [1., 0., 0.], [0., 1., 0.]).unwrap();
    assert!(camera.facing_sketch(plane).is_err());
}

#[test]
fn isometric_places_camera_on_positive_diagonal_with_y_up() {
    let iso = ViewportCamera::default().isometric();
    assert_eq!(iso.up, [0., 1., 0.]);
    assert!((iso.eye[0] - iso.eye[1]).abs() < 1e-9);
    assert!((iso.eye[1] - iso.eye[2]).abs() < 1e-9);
}
