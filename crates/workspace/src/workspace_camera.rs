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
const CAMERA_NEAR_RATIO: f64 = 0.01;
const CAMERA_FAR_RATIO: f64 = 100.0;
const MIN_FOV_DEGREES: f64 = 5.0;
const MAX_FOV_DEGREES: f64 = 120.0;

/// Returns `true` when `kind` uses a 3D viewport camera that persists across saves.
pub(crate) fn kind_persists_camera(kind: DocumentKind) -> bool {
    !matches!(kind, DocumentKind::Drawing)
}

/// Convert workspace camera state into a validated [`SavedDocumentCamera`].
pub(crate) fn to_saved_camera(
    camera: &CameraState,
    projection: ProjectionTypeEnum,
) -> Option<SavedDocumentCamera> {
    let distance = eye_target_distance(camera.eye, camera.target);
    let (scale, near, far) = frustum_bounds(distance, camera.fov_degrees);
    let saved = SavedDocumentCamera {
        eye: camera.eye,
        target: camera.target,
        up: camera.up,
        scale,
        near,
        far,
        projection: resolve_projection(camera, projection),
    };
    saved.validate().ok().map(|()| saved)
}

fn frustum_bounds(distance: f64, fov_degrees: f64) -> (f64, f64, f64) {
    let fov_rad = fov_degrees
        .clamp(MIN_FOV_DEGREES, MAX_FOV_DEGREES)
        .to_radians();
    let scale = (2.0 * distance * (fov_rad * 0.5).tan()).max(CAMERA_MIN_SCALE);
    let near = (distance * CAMERA_NEAR_RATIO).max(0.01);
    let far = (distance * CAMERA_FAR_RATIO).max(near + 100.0);
    (scale, near, far)
}

/// Convert a validated [`SavedDocumentCamera`] into workspace camera state and projection.
pub(crate) fn from_saved_camera(
    saved: &SavedDocumentCamera,
) -> Option<(CameraState, ProjectionTypeEnum)> {
    saved.validate().ok()?;
    let distance = eye_target_distance(saved.eye, saved.target);
    let fov_degrees = (2.0 * (saved.scale / (2.0 * distance)).atan())
        .to_degrees()
        .clamp(MIN_FOV_DEGREES, MAX_FOV_DEGREES);
    let state = CameraState {
        eye: saved.eye,
        target: saved.target,
        up: saved.up,
        fov_degrees,
        orthographic: saved.projection == ORTHOGRAPHIC_PROJECTION,
    };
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

fn resolve_projection(camera: &CameraState, projection: ProjectionTypeEnum) -> ProjectionTypeEnum {
    if projection == PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION {
        return projection;
    }
    if camera.orthographic {
        ORTHOGRAPHIC_PROJECTION
    } else {
        PERSPECTIVE_PROJECTION
    }
}

fn eye_target_distance(eye: [f64; 3], target: [f64; 3]) -> f64 {
    let dx = eye[0] - target[0];
    let dy = eye[1] - target[1];
    let dz = eye[2] - target[2];
    (dx * dx + dy * dy + dz * dz)
        .sqrt()
        .max(CAMERA_MIN_DISTANCE)
}
