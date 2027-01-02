// SPDX-License-Identifier: GPL-2.0-only
//! Pure scene & camera upload helpers mapping `WorkspaceDisplaySnapshot` to `ViewportScene`
//! and `ViewportCamera` with zero kernel or legacy owner dependencies.

use oblikovati_gui::BrowserFeatureRow;
use oblikovati_viewport::{ViewportCamera, ViewportScene, ViewportTriangle};
use oblikovati_workspace::{
    CameraState, WorkspaceBrowserItem, WorkspaceDisplaySnapshot, WorkspaceFaceMesh,
};
use std::collections::BTreeSet;

const DEFAULT_BACKGROUND_RGB: [f64; 3] = [0.16, 0.19, 0.23];
const DEFAULT_PART_RGBA: [f32; 4] = [0.72, 0.76, 0.82, 1.0];
const SURROUNDING_RGBA: [f32; 4] = [0.55, 0.60, 0.68, 0.35];

/// Build a validated [`ViewportScene`] directly from [`WorkspaceDisplaySnapshot`].
///
/// # Example
/// ```no_run
/// fn upload(snap: &oblikovati_workspace::WorkspaceDisplaySnapshot) {
///     let _ = oblikovati_head::runtime::scene_upload::build_viewport_scene(snap);
/// }
/// ```
pub fn build_viewport_scene(snapshot: &WorkspaceDisplaySnapshot) -> ViewportScene {
    let mut triangles = Vec::new();
    let dotted_faces = old_faces(snapshot);
    for (face_index, face) in snapshot.faces.iter().enumerate() {
        append_face_triangles(face_index, face, &mut triangles);
    }
    triangles.extend(snapshot.surroundings.iter().map(surrounding_triangle));
    ViewportScene {
        background: DEFAULT_BACKGROUND_RGB,
        dotted_faces,
        edge_colors: Default::default(),
        triangles,
    }
}

/// The faces that a feature keeps from its last valid shape, because it does not build now (#4405).
fn old_faces(snapshot: &WorkspaceDisplaySnapshot) -> BTreeSet<usize> {
    let failed = snapshot.browser_features.iter();
    let failed = failed.filter(|feature| !feature.healthy && !feature.suppressed);
    let failed: BTreeSet<_> = failed.map(|feature| feature.id).collect();
    let faces = snapshot.faces.iter().enumerate();
    let is_old = |face: &WorkspaceFaceMesh| failed.contains(&face.feature_id);
    faces
        .filter_map(|(index, face)| is_old(face).then_some(index))
        .collect()
}

/// The components around the edited one are in the picture only: a click goes to the edited one.
fn surrounding_triangle(positions: &[[f64; 3]; 3]) -> ViewportTriangle {
    ViewportTriangle {
        positions: positions.map(|at| at.map(|value| value as f32)),
        normals: None,
        color: SURROUNDING_RGBA,
        face_index: None,
    }
}

fn append_face_triangles(
    face_index: usize,
    face: &WorkspaceFaceMesh,
    out: &mut Vec<ViewportTriangle>,
) {
    for (tri_idx, positions) in face.triangles.iter().enumerate() {
        let normals = face
            .normals
            .get(tri_idx)
            .map(|n| n.map(|v| [v[0] as f32, v[1] as f32, v[2] as f32]));
        out.push(ViewportTriangle {
            positions: positions.map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]),
            normals,
            color: face.color.unwrap_or(DEFAULT_PART_RGBA),
            face_index: (!face.is_overlay).then_some(face_index),
        });
    }
}

/// Build an empty validated [`ViewportScene`] for zero-document / Home startup.
pub fn empty_viewport_scene() -> ViewportScene {
    ViewportScene {
        background: DEFAULT_BACKGROUND_RGB,
        dotted_faces: Default::default(),
        edge_colors: Default::default(),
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
    let (scale, near, far) = camera.frustum_bounds();
    ViewportCamera {
        eye: camera.eye,
        target: camera.target,
        up: camera.up,
        scale,
        near,
        far,
        perspective: !camera.orthographic,
        ..ViewportCamera::default()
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
    CameraState::from_scale(
        camera.eye,
        camera.target,
        camera.up,
        camera.scale,
        !camera.perspective,
    )
}

/// Map plain [`WorkspaceBrowserItem`] records to declarative [`BrowserFeatureRow`] entries.
pub fn build_browser_rows(items: &[WorkspaceBrowserItem]) -> Vec<BrowserFeatureRow> {
    items
        .iter()
        .map(|item| BrowserFeatureRow {
            id: item.id,
            name: item.name.clone(),
            kind: item.kind,
            suppressed: item.suppressed,
            healthy: item.healthy,
            health_summary: item.health_summary.clone(),
            extended_name: item.extended_name.clone(),
            editable: item.editable,
        })
        .collect()
}
