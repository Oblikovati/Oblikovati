// SPDX-License-Identifier: GPL-2.0-only
//! Pure scene & camera upload helpers mapping `WorkspaceDisplaySnapshot` to `ViewportScene`
//! and `ViewportCamera` with zero kernel or legacy owner dependencies.

use oblikovati_gui::BrowserFeatureRow;
use oblikovati_viewport::{ViewportCamera, ViewportScene, ViewportTriangle};
use oblikovati_workspace::{CameraState, WorkspaceBrowserItem, WorkspaceDisplaySnapshot};

const DEFAULT_BACKGROUND_RGB: [f64; 3] = [0.16, 0.19, 0.23];
const DEFAULT_PART_RGBA: [f32; 4] = [0.72, 0.76, 0.82, 1.0];
const DEFAULT_SKETCH3D_RGBA: [f32; 4] = [0.22, 0.78, 0.96, 1.0];
const SKETCH3D_RIBBON_HALF_WIDTH: f32 = 0.025;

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
    for (face_index, face) in snapshot.faces.iter().enumerate() {
        append_face_triangles(face_index, face, &mut triangles);
    }
    for poly in &snapshot.sketch3d_polylines {
        append_polyline_ribbon(poly, &mut triangles);
    }
    ViewportScene {
        background: DEFAULT_BACKGROUND_RGB,
        triangles,
    }
}

fn append_face_triangles(
    face_index: usize,
    face: &oblikovati_workspace::WorkspaceFaceMesh,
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
            color: DEFAULT_PART_RGBA,
            face_index: Some(face_index),
        });
    }
}

fn append_polyline_ribbon(points: &[[f64; 3]], out: &mut Vec<ViewportTriangle>) {
    for seg in points.windows(2) {
        let a = [seg[0][0] as f32, seg[0][1] as f32, seg[0][2] as f32];
        let b = [seg[1][0] as f32, seg[1][1] as f32, seg[1][2] as f32];
        let Some(off) = ribbon_offset(a, b) else {
            continue;
        };
        let a0 = [a[0] + off[0], a[1] + off[1], a[2] + off[2]];
        let a1 = [a[0] - off[0], a[1] - off[1], a[2] - off[2]];
        let b0 = [b[0] + off[0], b[1] + off[1], b[2] + off[2]];
        let b1 = [b[0] - off[0], b[1] - off[1], b[2] - off[2]];
        out.push(ribbon_tri([a0, b0, b1]));
        out.push(ribbon_tri([a0, b1, a1]));
    }
}

fn ribbon_offset(a: [f32; 3], b: [f32; 3]) -> Option<[f32; 3]> {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if !len.is_finite() || len <= 1e-6 {
        return None;
    }
    let up = if (d[2] / len).abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let s = [
        d[1] * up[2] - d[2] * up[1],
        d[2] * up[0] - d[0] * up[2],
        d[0] * up[1] - d[1] * up[0],
    ];
    let slen = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt().max(1e-6);
    let k = SKETCH3D_RIBBON_HALF_WIDTH / slen;
    Some([s[0] * k, s[1] * k, s[2] * k])
}

fn ribbon_tri(positions: [[f32; 3]; 3]) -> ViewportTriangle {
    ViewportTriangle {
        positions,
        normals: None,
        color: DEFAULT_SKETCH3D_RGBA,
        face_index: None,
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
    let (scale, near, far) = camera.frustum_bounds();
    ViewportCamera {
        eye: camera.eye,
        target: camera.target,
        up: camera.up,
        scale,
        near,
        far,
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
            kind: item.kind.clone(),
            suppressed: item.suppressed,
            healthy: item.healthy,
            health_summary: item.health_summary.clone(),
            editable: item.editable,
        })
        .collect()
}
