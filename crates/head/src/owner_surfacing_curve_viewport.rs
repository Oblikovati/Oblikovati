// SPDX-License-Identifier: GPL-2.0-only
//! Viewport rendering for committed `SurfacingOperation::Curve3D` bodies, live interactive
//! curve-placement previews, and viewport ray-plane CV point placement (M49 Sections 5k–5l, #4255).

use super::{
    SURFACING_CV_COLOR, SURFACING_HULL_COLOR, SurfacingViewportDisplayConfig, push_ribbon_segment,
};
use crate::owner::surfacing_studio::SurfacingToolSession;
use oblikovati_model::surfacing::NurbsCurve3D;
use oblikovati_viewport::ViewportTriangle;

/// Alias-style crisp cyan for committed 3D NURBS curves in linear RGBA.
pub const SURFACING_CURVE_COLOR: [f32; 4] = [0.15, 0.72, 0.98, 1.0];
/// Bright cyan for in-progress interactive curve tool previews in linear RGBA.
pub const SURFACING_CURVE_PREVIEW_COLOR: [f32; 4] = [0.20, 0.95, 1.0, 1.0];

const CURVE_SAMPLE_SEGMENTS: usize = 32;

/// Emit polyline ribbon triangles (plus optional hull and CV markers) for a committed `Curve3D`.
pub(super) fn append_curve_overlays(
    out: &mut Vec<ViewportTriangle>,
    curve: &NurbsCurve3D,
    cfg: SurfacingViewportDisplayConfig,
) {
    let diag = points_diagonal(&curve.control_points);
    let line_half_w = (diag * 0.004).clamp(0.012, 0.09);
    let cv_radius = (diag * 0.014).clamp(0.04, 0.25);

    emit_evaluated_curve(out, curve, line_half_w, SURFACING_CURVE_COLOR);

    if cfg.show_hulls {
        emit_polyline(
            out,
            &curve.control_points,
            line_half_w * 0.75,
            SURFACING_HULL_COLOR,
        );
    }
    if cfg.show_cvs {
        emit_point_markers(out, &curve.control_points, cv_radius, line_half_w * 1.15);
    }
}

/// Emit live viewport preview (CV markers, control polygon, and evaluated curve) for an active
/// point-placement curve tool session (`CvCurve`, `EditPointCurve`, `KeypointCurve`).
pub(super) fn append_active_curve_preview(
    out: &mut Vec<ViewportTriangle>,
    session: &SurfacingToolSession,
) {
    if !session.is_point_placement_curve_tool() || session.placed_points.is_empty() {
        return;
    }
    let diag = points_diagonal(&session.placed_points);
    let line_half_w = (diag * 0.005).clamp(0.015, 0.10);
    let cv_radius = (diag * 0.018).clamp(0.05, 0.30);

    emit_point_markers(out, &session.placed_points, cv_radius, line_half_w * 1.15);
    if session.placed_points.len() >= 2 {
        emit_polyline(
            out,
            &session.placed_points,
            line_half_w * 0.75,
            SURFACING_HULL_COLOR,
        );
        if let Some(curve) = session.preview_curve() {
            emit_evaluated_curve(out, &curve, line_half_w, SURFACING_CURVE_PREVIEW_COLOR);
        }
    }
}

fn emit_evaluated_curve(
    out: &mut Vec<ViewportTriangle>,
    curve: &NurbsCurve3D,
    half_w: f64,
    color: [f32; 4],
) {
    let (t0, t1) = curve.domain();
    if !t0.is_finite() || !t1.is_finite() || (t1 - t0).abs() <= 1e-12 {
        emit_polyline(out, &curve.control_points, half_w, color);
        return;
    }
    let mut prev = curve.eval(t0);
    for seg in 1..=CURVE_SAMPLE_SEGMENTS {
        let frac = seg as f64 / CURVE_SAMPLE_SEGMENTS as f64;
        let next = curve.eval(t0 + frac * (t1 - t0));
        push_ribbon_segment(out, prev, next, half_w, color);
        prev = next;
    }
}

fn emit_polyline(out: &mut Vec<ViewportTriangle>, pts: &[[f64; 3]], half_w: f64, color: [f32; 4]) {
    for pair in pts.windows(2) {
        push_ribbon_segment(out, pair[0], pair[1], half_w, color);
    }
}

fn emit_point_markers(
    out: &mut Vec<ViewportTriangle>,
    pts: &[[f64; 3]],
    radius: f64,
    half_w: f64,
) {
    for &pt in pts {
        for axis in 0..3 {
            let mut a = pt;
            let mut b = pt;
            a[axis] -= radius;
            b[axis] += radius;
            push_ribbon_segment(out, a, b, half_w, SURFACING_CV_COLOR);
        }
    }
}

fn points_diagonal(pts: &[[f64; 3]]) -> f64 {
    if pts.len() < 2 {
        return 4.0;
    }
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in pts {
        for axis in 0..3 {
            lo[axis] = lo[axis].min(p[axis]);
            hi[axis] = hi[axis].max(p[axis]);
        }
    }
    let dx = hi[0] - lo[0];
    let dy = hi[1] - lo[1];
    let dz = hi[2] - lo[2];
    let diag = (dx * dx + dy * dy + dz * dz).sqrt();
    if diag.is_finite() && diag > 1e-6 {
        diag
    } else {
        4.0
    }
}

/// Intersect a viewport ray `[origin, dir]` (matching `Viewport::view_line`) with `(plane_origin, plane_normal)`.
pub(in crate::owner) fn intersect_ray_with_plane(
    [origin, dir]: [[f64; 3]; 2],
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
) -> [f64; 3] {
    let denom = dir[0] * plane_normal[0] + dir[1] * plane_normal[1] + dir[2] * plane_normal[2];
    if denom.abs() > 1e-9 {
        let diff = [
            plane_origin[0] - origin[0],
            plane_origin[1] - origin[1],
            plane_origin[2] - origin[2],
        ];
        let t = (diff[0] * plane_normal[0] + diff[1] * plane_normal[1] + diff[2] * plane_normal[2])
            / denom;
        let hit = [
            origin[0] + dir[0] * t,
            origin[1] + dir[1] * t,
            origin[2] + dir[2] * t,
        ];
        if hit.iter().all(|v| v.is_finite()) {
            return hit;
        }
    }
    // Parallel ray fallback: project ray origin onto the plane.
    let n_sq = plane_normal[0] * plane_normal[0]
        + plane_normal[1] * plane_normal[1]
        + plane_normal[2] * plane_normal[2];
    if n_sq > 1e-12 {
        let dist = ((origin[0] - plane_origin[0]) * plane_normal[0]
            + (origin[1] - plane_origin[1]) * plane_normal[1]
            + (origin[2] - plane_origin[2]) * plane_normal[2])
            / n_sq;
        [
            origin[0] - dist * plane_normal[0],
            origin[1] - dist * plane_normal[1],
            origin[2] - dist * plane_normal[2],
        ]
    } else {
        [origin[0], origin[1], 0.0]
    }
}

impl_desktop_owner! {
    /// Handle a viewport click while an active point-placement surfacing curve tool is running.
    pub(in crate::owner) fn pick_surfacing_curve_point(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if self.files.workspace().active_document() != Some(document) {
            return Ok(None);
        }
        let is_curve_tool = self
            .surfacing_studio
            .active_session
            .as_ref()
            .is_some_and(|session| session.is_point_placement_curve_tool());
        if !is_curve_tool {
            return Ok(None);
        }
        let (plane_origin, plane_normal) = self
            .construction_aids
            .active_plane()
            .map(|plane| (plane.frame.recipe().origin, plane.frame.normal()))
            .unwrap_or(([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
        let raw_point = intersect_ray_with_plane(ray, plane_origin, plane_normal);
        let active_tool = self
            .surfacing_studio
            .active_session
            .as_ref()
            .map(|s| s.tool);
        let snapped = if matches!(
            active_tool,
            Some(
                oblikovati_gui::GuiSurfacingToolKind::CvCurve
                    | oblikovati_gui::GuiSurfacingToolKind::EditPointCurve
            )
        ) {
            self.files
                .workspace()
                .session(document)
                .ok()
                .and_then(|s| {
                    crate::owner::surfacing_studio::cv_triad::snap_point_to_existing_endpoint(
                        s.snapshot(),
                        raw_point,
                        crate::owner::surfacing_studio::cv_triad::CURVE_ENDPOINT_SNAP_TOL_CM,
                    )
                })
        } else {
            None
        };
        let (point, snap_label) = match snapped {
            Some((pt, label)) => (pt, Some(label)),
            None => (raw_point, None),
        };
        if let Some(session) = self.surfacing_studio.active_session.as_mut() {
            session.add_placed_point(point);
            session.last_snap_label = snap_label;
        }
        self.part_scenes.invalidate_presentation();
        Ok(Some(true))
    }
}
