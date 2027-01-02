// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_scale_has_limits_and_one_number_is_the_vertical_one() {
    assert_eq!(read_scales(&[5.0]), Ok([1.0, 5.0]));
    assert_eq!(read_scales(&[0.001, 500.0]), Ok(SCALES));
    assert!(read_scales(&[1.0, 0.0]).is_err());
    assert!(read_scales(&[1.0, 2.0, 3.0]).is_err());
}

#[test]
fn the_planes_keep_their_order() {
    assert_eq!(valid_planes([0.0, 30.0]), [LEAST_NEAR, 30.0]);
    assert_eq!(valid_planes([5.0, 6.0]), [5.0, 50.0]);
}

fn section_view(orthographic: bool) -> CameraState {
    let mut state = CameraState {
        orthographic,
        ..CameraState::default()
    };
    state.optics.scales = Some([2.0, 5.0]);
    state.optics.planes = Some([1.0, 30.0]);
    state
}

#[test]
fn only_an_orthographic_picture_has_two_scales() {
    let usual = scene_upload::build_viewport_camera(&CameraState::default());
    let shown = drawn_camera(&section_view(true));
    assert_eq!((shown.scale, shown.stretch), (usual.scale / 2.0, 2.5));
    assert_eq!((shown.near, shown.far), (1.0, 30.0));
    let perspective = drawn_camera(&section_view(false));
    assert_eq!((perspective.scale, perspective.stretch), (usual.scale, 1.0));
}

/// A second pass through the picture must not make the scales larger.
#[test]
fn the_camera_of_the_picture_is_the_camera_of_the_document() {
    let state = section_view(true);
    let back = camera_of_picture(&drawn_camera(&state), &state);
    assert!((back.fov_degrees - state.fov_degrees).abs() < 1e-9);
    assert_eq!((back.eye, back.optics), (state.eye, state.optics));
}
