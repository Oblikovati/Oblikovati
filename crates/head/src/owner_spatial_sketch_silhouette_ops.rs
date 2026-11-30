// SPDX-License-Identifier: GPL-2.0-only
//! Viewport overlays, solid face extraction, and model browser rows for Silhouette Curve.
use super::{BodyBounds, SpatialSilhouetteToolState};
use crate::owner::owner_blend::owner_spatial_sketch::{
    line::SpatialLineToolState, parallel::reset_constraint_tools,
};
use oblikovati_gui::{
    GuiBrowserSilhouetteCurve, GuiSpatialSilhouettePickMode, GuiSpatialSilhouetteState,
};
use oblikovati_martensite::{EvaluationFailure, NamedSolid};
use oblikovati_model::{
    feature::part::PartFeatureEvaluation,
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
    spatial_sketch::{SilhouetteFaceInput, SpatialSketch},
    theme::Rgba,
};
use oblikovati_viewport::{ViewportDatumAxis, ViewportDatumPlane};

const SILHOUETTE_YELLOW: Rgba = Rgba {
    r: 0.98,
    g: 0.86,
    b: 0.14,
    a: 1.0,
};
const BODY_CYAN_EDGE: Rgba = Rgba {
    r: 0.0,
    g: 0.88,
    b: 0.96,
    a: 0.95,
};
const BODY_CYAN_FILL: Rgba = Rgba {
    r: 0.0,
    g: 0.82,
    b: 0.94,
    a: 0.18,
};
const DIRECTION_BLUE: Rgba = Rgba {
    r: 0.12,
    g: 0.48,
    b: 0.98,
    a: 1.0,
};
const ARROW_GREEN: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.25,
    a: 1.0,
};
const EXCLUDE_FACE_BLUE_FILL: Rgba = Rgba {
    r: 0.15,
    g: 0.45,
    b: 0.95,
    a: 0.42,
};
const EXCLUDE_FACE_GREEN_OUTLINE: Rgba = Rgba {
    r: 0.15,
    g: 0.88,
    b: 0.28,
    a: 1.0,
};

pub(in crate::owner) fn browser_silhouette_curves(
    snapshot: &DocumentSnapshot,
) -> Vec<GuiBrowserSilhouetteCurve> {
    let mut rows = Vec::new();
    for sketch in snapshot.sketches.spatial_sketches() {
        for curve in sketch.silhouette_curves() {
            rows.push(GuiBrowserSilhouetteCurve {
                sketch: sketch.id(),
                id: curve.id,
                ordinal: curve.ordinal,
            });
        }
    }
    rows
}

pub(in crate::owner) fn append_spatial_silhouette_curves(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    _state: &SpatialLineToolState,
) {
    for curve in sketch.silhouette_curves() {
        for &seg in &curve.segments {
            push_seg(axes, seg[0], seg[1], SILHOUETTE_YELLOW, 2.5);
        }
    }
}

pub(in crate::owner) fn append_silhouette_preview(
    axes: &mut Vec<ViewportDatumAxis>,
    planes: &mut Vec<ViewportDatumPlane>,
    state: &SpatialLineToolState,
) {
    let sil = &state.silhouette;
    if !sil.active || sil.update_error.is_some() {
        return;
    }
    if let Some((bmin, bmax)) = sil.body_bounds {
        append_cyan_body_highlight(axes, planes, bmin, bmax);
        if let Some(dir) = sil.direction {
            append_direction_axis_and_arrows(axes, bmin, bmax, dir);
        }
    }
    append_excluded_face_overlays(axes, planes, sil);
}

fn append_cyan_body_highlight(
    axes: &mut Vec<ViewportDatumAxis>,
    planes: &mut Vec<ViewportDatumPlane>,
    bmin: [f64; 3],
    bmax: [f64; 3],
) {
    let c000 = [bmin[0], bmin[1], bmin[2]];
    let c100 = [bmax[0], bmin[1], bmin[2]];
    let c110 = [bmax[0], bmax[1], bmin[2]];
    let c010 = [bmin[0], bmax[1], bmin[2]];
    let c001 = [bmin[0], bmin[1], bmax[2]];
    let c101 = [bmax[0], bmin[1], bmax[2]];
    let c111 = [bmax[0], bmax[1], bmax[2]];
    let c011 = [bmin[0], bmax[1], bmax[2]];
    for [a, b] in [
        [c000, c100],
        [c100, c110],
        [c110, c010],
        [c010, c000],
        [c001, c101],
        [c101, c111],
        [c111, c011],
        [c011, c001],
        [c000, c001],
        [c100, c101],
        [c110, c111],
        [c010, c011],
    ] {
        push_seg(axes, a, b, BODY_CYAN_EDGE, 2.2);
    }
    planes.push(ViewportDatumPlane {
        corners: [c001, c101, c111, c011],
        fill: BODY_CYAN_FILL,
        border: BODY_CYAN_EDGE,
    });
}

fn append_direction_axis_and_arrows(
    axes: &mut Vec<ViewportDatumAxis>,
    bmin: [f64; 3],
    bmax: [f64; 3],
    dir: [f64; 3],
) {
    let center = [
        0.5 * (bmin[0] + bmax[0]),
        0.5 * (bmin[1] + bmax[1]),
        0.5 * (bmin[2] + bmax[2]),
    ];
    let diag =
        ((bmax[0] - bmin[0]).powi(2) + (bmax[1] - bmin[1]).powi(2) + (bmax[2] - bmin[2]).powi(2))
            .sqrt()
            .max(2.0);
    let half = diag * 0.65;
    let start = add(center, scale(dir, -half));
    let end = add(center, scale(dir, half));
    push_seg(axes, start, end, DIRECTION_BLUE, 2.6);
    push_cross(axes, start, 0.22, SILHOUETTE_YELLOW);
    push_cross(axes, end, 0.22, SILHOUETTE_YELLOW);

    let (u, v) = ortho_basis(dir);
    let offset = diag * 0.45;
    let arrow_len = diag * 0.35;
    for side in [u, scale(u, -1.0)] {
        let base = add(center, scale(side, offset));
        let tip = add(base, scale(dir, arrow_len));
        push_seg(axes, base, tip, ARROW_GREEN, 2.4);
        let head = arrow_len * 0.28;
        let barb_a = add(add(tip, scale(dir, -head)), scale(v, head * 0.5));
        let barb_b = add(add(tip, scale(dir, -head)), scale(v, -head * 0.5));
        push_seg(axes, tip, barb_a, ARROW_GREEN, 2.2);
        push_seg(axes, tip, barb_b, ARROW_GREEN, 2.2);
    }
}

fn append_excluded_face_overlays(
    axes: &mut Vec<ViewportDatumAxis>,
    planes: &mut Vec<ViewportDatumPlane>,
    sil: &SpatialSilhouetteToolState,
) {
    for face in &sil.excluded_faces {
        for &seg in &face.segments {
            push_seg(axes, seg[0], seg[1], EXCLUDE_FACE_GREEN_OUTLINE, 2.8);
        }
        if let Some(corners) =
            face_quad_corners(face.origin, face.x_axis, face.y_axis, &face.segments)
        {
            planes.push(ViewportDatumPlane {
                corners,
                fill: EXCLUDE_FACE_BLUE_FILL,
                border: EXCLUDE_FACE_GREEN_OUTLINE,
            });
        }
    }
}

fn face_quad_corners(
    origin: [f64; 3],
    x_axis: [f64; 3],
    y_axis: [f64; 3],
    segments: &[[[f64; 3]; 2]],
) -> Option<[[f64; 3]; 4]> {
    if segments.is_empty() {
        return None;
    }
    let mut u_min = f64::INFINITY;
    let mut u_max = f64::NEG_INFINITY;
    let mut v_min = f64::INFINITY;
    let mut v_max = f64::NEG_INFINITY;
    for pt in segments.iter().flatten() {
        let rel = [pt[0] - origin[0], pt[1] - origin[1], pt[2] - origin[2]];
        let u = dot(rel, x_axis);
        let v = dot(rel, y_axis);
        u_min = u_min.min(u);
        u_max = u_max.max(u);
        v_min = v_min.min(v);
        v_max = v_max.max(v);
    }
    if !u_min.is_finite() || !v_min.is_finite() {
        return None;
    }
    let corner = |u: f64, v: f64| add(add(origin, scale(x_axis, u)), scale(y_axis, v));
    Some([
        corner(u_min, v_min),
        corner(u_max, v_min),
        corner(u_max, v_max),
        corner(u_min, v_max),
    ])
}

pub(in crate::owner) fn collect_solid_faces_and_bounds(
    eval: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> Result<(Vec<SilhouetteFaceInput>, Option<BodyBounds>), String> {
    let mut faces = Vec::new();
    let mut bmin = [f64::INFINITY; 3];
    let mut bmax = [f64::NEG_INFINITY; 3];
    let mut any_point = false;
    for (_, body) in eval.ordered_body_outputs() {
        let keys = body.face_reference_keys(history, guid)?;
        for key in keys {
            let Ok(plane) = body.face_plane(history, guid, &key) else {
                continue;
            };
            let recipe = plane.recipe();
            let normal = cross(recipe.x_axis, recipe.y_axis);
            let segments = body
                .face_outlines(history, guid, Some(&key), crate::part_scene::DISPLAY_MESH)
                .unwrap_or_default();
            for pt in segments.iter().flatten() {
                any_point = true;
                for i in 0..3 {
                    bmin[i] = bmin[i].min(pt[i]);
                    bmax[i] = bmax[i].max(pt[i]);
                }
            }
            faces.push(SilhouetteFaceInput {
                key,
                normal,
                segments,
            });
        }
    }
    Ok((faces, any_point.then_some((bmin, bmax))))
}

fn push_seg(axes: &mut Vec<ViewportDatumAxis>, a: [f64; 3], b: [f64; 3], color: Rgba, width: f32) {
    axes.push(ViewportDatumAxis {
        endpoints: [a, b],
        color,
        width,
        selected: false,
    });
}

fn push_cross(axes: &mut Vec<ViewportDatumAxis>, p: [f64; 3], r: f64, color: Rgba) {
    for d in [[r, 0.0, 0.0], [0.0, r, 0.0], [0.0, 0.0, r]] {
        push_seg(axes, add(p, scale(d, -1.0)), add(p, d), color.clone(), 2.2);
    }
}

fn ortho_basis(dir: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let up = if dir[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = normalize(cross(dir, up));
    let v = normalize(cross(dir, u));
    (u, v)
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(v: [f64; 3]) -> [f64; 3] {
    let l = dot(v, v).sqrt();
    if l <= 1e-9 {
        [1.0, 0.0, 0.0]
    } else {
        scale(v, 1.0 / l)
    }
}

impl SpatialSilhouetteToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.editing = None;
        self.pick_mode = GuiSpatialSilhouettePickMode::Direction;
        self.body_name = None;
        self.body_bounds = None;
        self.direction_label = None;
        self.direction = None;
        self.exclude_straight_faces = false;
        self.exclude_internal_faces = false;
        self.excluded_faces.clear();
        self.update_error = None;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active || self.update_error.is_some() {
            return None;
        }
        Some(match self.pick_mode {
            GuiSpatialSilhouettePickMode::Body => "Select body",
            GuiSpatialSilhouettePickMode::Direction => "Select direction",
            GuiSpatialSilhouettePickMode::Faces => "Select faces to exclude",
        })
    }

    pub(in crate::owner) fn gui_state(&self) -> GuiSpatialSilhouetteState {
        let has_inputs = self.body_name.is_some() && self.direction.is_some();
        GuiSpatialSilhouetteState {
            active: self.active,
            editing: self.editing,
            pick_mode: self.pick_mode,
            body_name: self.body_name.clone(),
            body_highlighted_cyan: self.active
                && self.update_error.is_none()
                && self.body_name.is_some(),
            direction_label: self.direction_label.clone(),
            direction_preview_visible: self.active
                && self.update_error.is_none()
                && self.direction.is_some(),
            exclude_straight_faces: self.exclude_straight_faces,
            exclude_internal_faces: self.exclude_internal_faces,
            excluded_face_count: self.excluded_faces.len(),
            can_ok: has_inputs,
            can_apply: self.editing.is_none() && has_inputs,
            update_error: self.update_error.clone(),
        }
    }
}

pub(in crate::owner) fn clear_other_spatial_tools(st: &mut SpatialLineToolState) {
    st.active = false;
    st.point.active = false;
    st.point.clear_coords();
    st.arc.mode = None;
    st.arc.points.clear();
    st.arc.clear_selection();
    st.bend.active = false;
    st.bend.clear_selection();
    reset_constraint_tools(st);
    st.spline.clear_selection();
    st.clear_pending_input();
    st.selected_line = None;
    st.reposition_preview = false;
    st.selected_constraint = None;
    st.coincident_error = false;
    st.candidates.clear();
    st.pick_cue = None;
}
