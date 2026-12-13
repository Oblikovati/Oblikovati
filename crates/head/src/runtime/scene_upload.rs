// SPDX-License-Identifier: GPL-2.0-only
//! Pure scene & camera upload helpers mapping `WorkspaceDisplaySnapshot` to `ViewportScene`
//! and `ViewportCamera` with zero kernel or legacy owner dependencies.

use oblikovati_gui::BrowserFeatureRow;
use oblikovati_viewport::{ViewportCamera, ViewportScene, ViewportTriangle};
use oblikovati_workspace::{CameraState, WorkspaceBrowserItem, WorkspaceDisplaySnapshot};

const DEFAULT_BACKGROUND_RGB: [f64; 3] = [0.16, 0.19, 0.23];
const DEFAULT_PART_RGBA: [f32; 4] = [0.72, 0.76, 0.82, 1.0];
const CAMERA_DEFAULT_SCALE: f64 = 20.0;
const CAMERA_MIN_DISTANCE: f64 = 1.0e-3; // tol:camera minimum non-degenerate eye-target distance
const CAMERA_NEAR_RATIO: f64 = 0.01;
const CAMERA_FAR_RATIO: f64 = 100.0;

/// Build a validated [`ViewportScene`] directly from [`WorkspaceDisplaySnapshot`].
pub fn build_viewport_scene(snapshot: &WorkspaceDisplaySnapshot) -> ViewportScene {
    let mut triangles = Vec::new();
    for (face_index, face) in snapshot.faces.iter().enumerate() {
        for (tri_idx, positions) in face.triangles.iter().enumerate() {
            let normals = face
                .normals
                .get(tri_idx)
                .map(|n| n.map(|v| [v[0] as f32, v[1] as f32, v[2] as f32]));
            triangles.push(ViewportTriangle {
                positions: positions.map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]),
                normals,
                color: DEFAULT_PART_RGBA,
                face_index: Some(face_index),
            });
        }
    }
    ViewportScene {
        background: DEFAULT_BACKGROUND_RGB,
        triangles,
    }
}

/// Build an empty validated [`ViewportScene`] for zero-document / Home startup.
pub fn empty_viewport_scene() -> ViewportScene {
    ViewportScene {
        background: DEFAULT_BACKGROUND_RGB,
        triangles: Vec::new(),
    }
}

/// Convert [`Workspace`]'s headless [`CameraState`] to [`ViewportCamera`].
///
/// # Example
/// ```no_run
/// let vp = oblikovati_head::runtime::scene_upload::build_viewport_camera(&oblikovati_workspace::CameraState::default());
/// assert!(!vp.perspective);
/// ```
pub fn build_viewport_camera(camera: &CameraState) -> ViewportCamera {
    let distance = eye_target_distance(camera.eye, camera.target);
    let fov_rad = camera.fov_degrees.clamp(5.0, 120.0).to_radians();
    let scale = (2.0 * distance * (fov_rad * 0.5).tan()).max(CAMERA_DEFAULT_SCALE * 0.05);
    ViewportCamera {
        eye: camera.eye,
        target: camera.target,
        up: camera.up,
        scale,
        near: (distance * CAMERA_NEAR_RATIO).max(0.01),
        far: (distance * CAMERA_FAR_RATIO).max(100.0),
        perspective: !camera.orthographic,
    }
}

/// Convert a live [`ViewportCamera`] back into headless workspace [`CameraState`].
///
/// # Example
/// ```no_run
/// let state = oblikovati_head::runtime::scene_upload::camera_state_from_viewport(&oblikovati_viewport::ViewportCamera::default());
/// assert!(state.orthographic);
/// ```
pub fn camera_state_from_viewport(camera: &ViewportCamera) -> CameraState {
    let distance = eye_target_distance(camera.eye, camera.target);
    let fov_degrees = (2.0 * (camera.scale / (2.0 * distance)).atan())
        .to_degrees()
        .clamp(5.0, 120.0);
    CameraState {
        eye: camera.eye,
        target: camera.target,
        up: camera.up,
        fov_degrees,
        orthographic: !camera.perspective,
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

/// Map plain [`WorkspaceBrowserItem`] records to declarative [`BrowserFeatureRow`] entries.
pub fn build_browser_rows(items: &[WorkspaceBrowserItem]) -> Vec<BrowserFeatureRow> {
    items
        .iter()
        .map(|item| BrowserFeatureRow {
            id: item.id,
            name: item.name.clone(),
            kind: item.kind.clone(),
            suppressed: item.suppressed,
            healthy: item.healthy,
            health_summary: item.health_summary.clone(),
            editable: item.editable,
        })
        .collect()
}
