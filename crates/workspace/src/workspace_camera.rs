// SPDX-License-Identifier: GPL-2.0-only
//! Conversion between [`CameraState`] and persisted [`SavedDocumentCamera`] frames.

use crate::{session::OpenDocument, types::CameraState};
use oblikovati_api::types::{
    ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION,
    PartDesignViewCamera, ProjectionTypeEnum,
};
use oblikovati_foundation::DocumentKind;
use oblikovati_storage::{RawDocumentPackage, SavedDocumentCamera};

const CAMERA_MIN_DISTANCE: f64 = 1.0e-3; // tol:camera minimum non-degenerate eye-target distance
const CAMERA_MIN_SCALE: f64 = 1.0; // tol:camera minimum orthographic view height
const CAMERA_MIN_NEAR: f64 = 0.01; // tol:camera minimum positive near clip distance
const CAMERA_MIN_FAR_SPAN: f64 = 100.0;
const CAMERA_NEAR_RATIO: f64 = 0.01;
const CAMERA_FAR_RATIO: f64 = 100.0;
const MIN_FOV_DEGREES: f64 = 5.0;
const MAX_FOV_DEGREES: f64 = 120.0;

/// Derived viewport view height (`scale`) and clipping planes (`near`, `far`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraFrustum {
    pub scale: f64,
    pub near: f64,
    pub far: f64,
}

/// Compute viewport `scale`, `near`, and `far` bounds from a headless [`CameraState`].
///
/// # Example
/// ```
/// let frustum = oblikovati_workspace::camera_frustum_from_state(
///     &oblikovati_workspace::CameraState::default(),
/// );
/// assert!(frustum.scale > 0.0 && frustum.near > 0.0 && frustum.far > frustum.near);
/// ```
pub fn camera_frustum_from_state(camera: &CameraState) -> CameraFrustum {
    let distance = eye_target_distance(camera.eye, camera.target);
    let fov_rad = camera
        .fov_degrees
        .clamp(MIN_FOV_DEGREES, MAX_FOV_DEGREES)
        .to_radians();
    let scale = (2.0 * distance * (fov_rad * 0.5).tan()).max(CAMERA_MIN_SCALE);
    let near = (distance * CAMERA_NEAR_RATIO).max(CAMERA_MIN_NEAR);
    let far = (distance * CAMERA_FAR_RATIO).max(near + CAMERA_MIN_FAR_SPAN);
    CameraFrustum { scale, near, far }
}

/// Convert viewport camera pose and view height (`scale`) into headless [`CameraState`].
///
/// # Example
/// ```
/// let state = oblikovati_workspace::camera_state_from_scale(
///     [0.0, 0.0, 20.0],
///     [0.0, 0.0, 0.0],
///     [0.0, 1.0, 0.0],
///     20.0,
///     true,
/// );
/// assert!(state.orthographic && state.fov_degrees > 5.0);
/// ```
pub fn camera_state_from_scale(
    eye: [f64; 3],
    target: [f64; 3],
    up: [f64; 3],
    scale: f64,
    orthographic: bool,
) -> CameraState {
    let distance = eye_target_distance(eye, target);
    let fov_degrees = (2.0 * (scale / (2.0 * distance)).atan())
        .to_degrees()
        .clamp(MIN_FOV_DEGREES, MAX_FOV_DEGREES);
    CameraState {
        eye,
        target,
        up,
        fov_degrees,
        orthographic,
    }
}

/// Resolve the effective [`ProjectionTypeEnum`] for `orthographic`, preserving
/// [`PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION`] when perspective mode stays active.
///
/// # Example
/// ```
/// use oblikovati_api::types::{
///     ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION,
///     PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION,
/// };
/// use oblikovati_workspace::resolve_camera_projection;
///
/// assert_eq!(
///     resolve_camera_projection(false, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION),
///     PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION
/// );
/// assert_eq!(
///     resolve_camera_projection(true, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION),
///     ORTHOGRAPHIC_PROJECTION
/// );
/// assert_eq!(
///     resolve_camera_projection(false, ORTHOGRAPHIC_PROJECTION),
///     PERSPECTIVE_PROJECTION
/// );
/// ```
pub fn resolve_camera_projection(
    orthographic: bool,
    current_projection: ProjectionTypeEnum,
) -> ProjectionTypeEnum {
    if orthographic {
        return ORTHOGRAPHIC_PROJECTION;
    }
    if current_projection == PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION {
        return current_projection;
    }
    PERSPECTIVE_PROJECTION
}

/// Returns `true` when `kind` uses a 3D viewport camera that persists across saves.
pub(crate) fn kind_persists_camera(kind: DocumentKind) -> bool {
    !matches!(kind, DocumentKind::Drawing)
}

/// Convert workspace camera state into a validated [`SavedDocumentCamera`].
pub(crate) fn to_saved_camera(
    camera: &CameraState,
    projection: ProjectionTypeEnum,
) -> Option<SavedDocumentCamera> {
    let frustum = camera_frustum_from_state(camera);
    let saved = SavedDocumentCamera {
        eye: camera.eye,
        target: camera.target,
        up: camera.up,
        scale: frustum.scale,
        near: frustum.near,
        far: frustum.far,
        projection: resolve_camera_projection(camera.orthographic, projection),
    };
    saved.validate().ok().map(|()| saved)
}

/// Convert a validated [`SavedDocumentCamera`] into workspace camera state and projection.
pub(crate) fn from_saved_camera(
    saved: &SavedDocumentCamera,
) -> Option<(CameraState, ProjectionTypeEnum)> {
    saved.validate().ok()?;
    let state = camera_state_from_scale(
        saved.eye,
        saved.target,
        saved.up,
        saved.scale,
        saved.projection == ORTHOGRAPHIC_PROJECTION,
    );
    Some((state, saved.projection))
}

/// Extract a persisted camera from `pkg`, delegating fallback resolution to [`SavedDocumentCamera`].
pub(crate) fn extract_opened_camera(
    pkg: &RawDocumentPackage,
    doc: &OpenDocument,
) -> Option<(CameraState, ProjectionTypeEnum)> {
    if !kind_persists_camera(doc.kind()) {
        return None;
    }
    let persisted = pkg.restore_saved_camera().ok().flatten();
    let saved = SavedDocumentCamera::resolve_opened(persisted, active_part_view_camera(doc))?;
    from_saved_camera(&saved)
}

fn active_part_view_camera(doc: &OpenDocument) -> Option<&PartDesignViewCamera> {
    let OpenDocument::Part(session) = doc else {
        return None;
    };
    session.document().design_views().active()?.camera()
}

fn eye_target_distance(eye: [f64; 3], target: [f64; 3]) -> f64 {
    let dx = eye[0] - target[0];
    let dy = eye[1] - target[1];
    let dz = eye[2] - target[2];
    (dx * dx + dy * dy + dz * dz)
        .sqrt()
        .max(CAMERA_MIN_DISTANCE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frustum_and_scale_round_trip_and_clamp_fov() {
        let state = CameraState {
            eye: [0.0, 0.0, 20.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            fov_degrees: 45.0,
            orthographic: false,
        };
        let frustum = camera_frustum_from_state(&state);
        let back = camera_state_from_scale(
            state.eye,
            state.target,
            state.up,
            frustum.scale,
            state.orthographic,
        );
        assert!((back.fov_degrees - 45.0).abs() < 1e-9);
        assert_eq!(
            camera_state_from_scale(state.eye, state.target, state.up, 1.0e-6, true).fov_degrees,
            MIN_FOV_DEGREES
        );
        assert_eq!(
            camera_state_from_scale(state.eye, state.target, state.up, 1.0e6, true).fov_degrees,
            MAX_FOV_DEGREES
        );
    }

    #[test]
    fn resolve_camera_projection_preserves_perspective_with_ortho_faces() {
        assert_eq!(
            resolve_camera_projection(false, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION),
            PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION
        );
        assert_eq!(
            resolve_camera_projection(true, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION),
            ORTHOGRAPHIC_PROJECTION
        );
        assert_eq!(
            resolve_camera_projection(false, ORTHOGRAPHIC_PROJECTION),
            PERSPECTIVE_PROJECTION
        );
        assert_eq!(
            resolve_camera_projection(true, PERSPECTIVE_PROJECTION),
            ORTHOGRAPHIC_PROJECTION
        );
    }
}
