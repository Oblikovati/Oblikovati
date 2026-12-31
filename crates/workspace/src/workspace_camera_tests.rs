// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `workspace_camera` frustum/scale and projection conversions.

use crate::types::CameraState;
use crate::workspace_camera::{MAX_FOV_DEGREES, MIN_FOV_DEGREES};
use oblikovati_api::types::{
    ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION,
};

#[test]
fn frustum_and_scale_round_trip_and_clamp_fov() {
    let state = CameraState {
        eye: [0.0, 0.0, 20.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
        fov_degrees: 45.0,
        orthographic: false,
        ..CameraState::default()
    };
    let (scale, _, _) = state.frustum_bounds();
    let back =
        CameraState::from_scale(state.eye, state.target, state.up, scale, state.orthographic);
    assert!((back.fov_degrees - 45.0).abs() < 1e-9);
    assert_eq!(
        CameraState::from_scale(state.eye, state.target, state.up, 1.0e-6, true).fov_degrees,
        MIN_FOV_DEGREES
    );
    assert_eq!(
        CameraState::from_scale(state.eye, state.target, state.up, 1.0e6, true).fov_degrees,
        MAX_FOV_DEGREES
    );
}

#[test]
fn resolve_camera_projection_preserves_perspective_with_ortho_faces() {
    assert_eq!(
        CameraState::resolve_projection(false, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION),
        PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION
    );
    assert_eq!(
        CameraState::resolve_projection(true, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION),
        ORTHOGRAPHIC_PROJECTION
    );
    assert_eq!(
        CameraState::resolve_projection(false, ORTHOGRAPHIC_PROJECTION),
        PERSPECTIVE_PROJECTION
    );
    assert_eq!(
        CameraState::resolve_projection(true, PERSPECTIVE_PROJECTION),
        ORTHOGRAPHIC_PROJECTION
    );
}
