// SPDX-License-Identifier: GPL-2.0-only
//! Viewport isoparm wireframe, CV marker, Hull control-polygon, and 3D curve overlay generation
//! for Advanced Surfacing features (M49 Section 5h–5l, #4255/#4260/#4261).

#[path = "owner_surfacing_curve_viewport.rs"]
mod curve_viewport;
#[path = "owner_surfacing_diagnostics.rs"]
pub(super) mod diagnostics;
#[path = "owner_surfacing_preview.rs"]
mod preview;
#[path = "owner_surfacing_viewport_pick.rs"]
pub(super) mod viewport_pick;

pub use curve_viewport::{SURFACING_CURVE_COLOR, SURFACING_CURVE_PREVIEW_COLOR};
#[cfg(test)]
pub(crate) use preview::{
    SURFACING_EXTEND_ARROW_COLOR, SURFACING_FILLET_ARROW_COLOR, SURFACING_PREVIEW_SHADED_COLOR,
    SURFACING_TRIM_KEEP_COLOR, SURFACING_TRIM_REMOVE_COLOR,
};

use oblikovati_gui::GuiActiveSurfaceInfo;
use oblikovati_model::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    surfacing::primary_surfaces::NurbsSurfacePatch,
};
use oblikovati_viewport::{ViewportScene, ViewportTriangle};

/// Alias-style isoparm wireframe green in linear RGBA.
pub const SURFACING_ISOPARM_COLOR: [f32; 4] = [0.10, 0.82, 0.28, 1.0];
/// Control-vertex (CV) diamond/crosshair marker red in linear RGBA.
pub const SURFACING_CV_COLOR: [f32; 4] = [0.95, 0.20, 0.15, 1.0];
/// Control-polygon hull line muted amber in linear RGBA.
pub const SURFACING_HULL_COLOR: [f32; 4] = [0.75, 0.55, 0.20, 1.0];

const ISOPARM_CURVE_SEGMENTS: usize = 16;

/// Display flags driving surfacing viewport overlays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SurfacingViewportDisplayConfig {
    pub show_isoparms: bool,
    pub isoparm_display_spans: u8,
    pub show_cvs: bool,
    pub show_hulls: bool,
}

impl SurfacingViewportDisplayConfig {
    fn any_enabled(self) -> bool {
        (self.show_isoparms && self.isoparm_display_spans > 0) || self.show_cvs || self.show_hulls
    }
}

/// Extract all NURBS patches represented by a `SurfacingOperation`.
pub(super) fn extract_surfacing_patches(op: &SurfacingOperation) -> Vec<NurbsSurfacePatch> {
    if let Ok(patch) = op.build_patch() {
        return vec![patch];
    }
    let Ok(body) = op.build_body_model() else {
        return Vec::new();
    };
    body.faces
        .iter()
        .filter_map(|face| face.surface.bspline.as_ref())
        .filter_map(|bs| NurbsSurfacePatch::from_bspline_surface_model(bs).ok())
        .collect()
}

/// Compute the Control Panel degree/span readout for a feature's patches.
pub(super) fn summarize_surface_info(
    name: &str,
    patches: &[NurbsSurfacePatch],
) -> Option<GuiActiveSurfaceInfo> {
    let first = patches.first()?;
    Some(GuiActiveSurfaceInfo {
        name: name.to_string(),
        u_degree: first.u_degree,
        v_degree: first.v_degree,
        u_spans: knot_span_count(&first.u_knots, first.u_degree),
        v_spans: knot_span_count(&first.v_knots, first.v_degree),
        patch_count: patches.len(),
    })
}

fn knot_span_count(knots: &[f64], degree: usize) -> usize {
    if knots.len() <= 2 * degree + 1 {
        return 1;
    }
    let start = degree;
    let end = knots.len() - degree - 1;
    let mut spans = 0usize;
    for i in start..end {
        if (knots[i + 1] - knots[i]).abs() > 1e-9 {
            spans += 1;
        }
    }
    spans.max(1)
}

/// Emit isoparm, CV, and hull overlay triangles for one NURBS patch.
pub(super) fn append_patch_overlays(
    out: &mut Vec<ViewportTriangle>,
    patch: &NurbsSurfacePatch,
    cfg: SurfacingViewportDisplayConfig,
) {
    if !cfg.any_enabled() {
        return;
    }
    let diag = patch_diagonal(patch);
    let line_half_w = (diag * 0.0025).clamp(0.008, 0.08);
    let normal_lift = (diag * 0.001).clamp(0.002, 0.02);
    let cv_radius = (diag * 0.012).clamp(0.03, 0.25);

    if cfg.show_isoparms && cfg.isoparm_display_spans > 0 {
        emit_isoparms(
            out,
            patch,
            cfg.isoparm_display_spans,
            line_half_w,
            normal_lift,
        );
    }
    if cfg.show_hulls {
        emit_hulls(out, patch, line_half_w * 0.85);
    }
    if cfg.show_cvs {
        emit_cvs(out, patch, cv_radius, line_half_w * 1.15);
    }
}

fn emit_isoparms(
    out: &mut Vec<ViewportTriangle>,
    patch: &NurbsSurfacePatch,
    spans: u8,
    half_w: f64,
    lift: f64,
) {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let count = usize::from(spans) + 2;
    let denom = (count - 1) as f64;
    for i in 0..count {
        let frac = i as f64 / denom;
        let u = u0 + frac * (u1 - u0);
        emit_isoparm_curve(out, patch, half_w, lift, |t| (u, v0 + t * (v1 - v0)));
        let v = v0 + frac * (v1 - v0);
        emit_isoparm_curve(out, patch, half_w, lift, |t| (u0 + t * (u1 - u0), v));
    }
}

fn emit_isoparm_curve<F: Fn(f64) -> (f64, f64)>(
    out: &mut Vec<ViewportTriangle>,
    patch: &NurbsSurfacePatch,
    half_w: f64,
    lift: f64,
    uv_at: F,
) {
    let mut prev = sample_lifted(patch, uv_at(0.0), lift);
    for seg in 1..=ISOPARM_CURVE_SEGMENTS {
        let t = seg as f64 / ISOPARM_CURVE_SEGMENTS as f64;
        let next = sample_lifted(patch, uv_at(t), lift);
        push_ribbon_segment(out, prev, next, half_w, SURFACING_ISOPARM_COLOR);
        prev = next;
    }
}

fn sample_lifted(patch: &NurbsSurfacePatch, (u, v): (f64, f64), lift: f64) -> [f64; 3] {
    let pt = patch.eval(u, v);
    let Some(n) = patch.normal(u, v) else {
        return pt;
    };
    [
        pt[0] + n[0] * lift,
        pt[1] + n[1] * lift,
        pt[2] + n[2] * lift,
    ]
}

fn emit_hulls(out: &mut Vec<ViewportTriangle>, patch: &NurbsSurfacePatch, half_w: f64) {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    for iu in 0..nu {
        for iv in 0..nv.saturating_sub(1) {
            push_ribbon_segment(
                out,
                patch.cv_grid[iu][iv],
                patch.cv_grid[iu][iv + 1],
                half_w,
                SURFACING_HULL_COLOR,
            );
        }
    }
    for iv in 0..nv {
        for iu in 0..nu.saturating_sub(1) {
            push_ribbon_segment(
                out,
                patch.cv_grid[iu][iv],
                patch.cv_grid[iu + 1][iv],
                half_w,
                SURFACING_HULL_COLOR,
            );
        }
    }
}

fn emit_cvs(out: &mut Vec<ViewportTriangle>, patch: &NurbsSurfacePatch, radius: f64, half_w: f64) {
    for row in &patch.cv_grid {
        for &pt in row {
            for axis in 0..3 {
                let mut a = pt;
                let mut b = pt;
                a[axis] -= radius;
                b[axis] += radius;
                push_ribbon_segment(out, a, b, half_w, SURFACING_CV_COLOR);
            }
        }
    }
}

fn patch_diagonal(patch: &NurbsSurfacePatch) -> f64 {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for row in &patch.cv_grid {
        for p in row {
            for axis in 0..3 {
                lo[axis] = lo[axis].min(p[axis]);
                hi[axis] = hi[axis].max(p[axis]);
            }
        }
    }
    let dx = hi[0] - lo[0];
    let dy = hi[1] - lo[1];
    let dz = hi[2] - lo[2];
    let diag = (dx * dx + dy * dy + dz * dz).sqrt();
    if diag.is_finite() && diag > 1e-6 {
        diag
    } else {
        1.0
    }
}

pub(super) fn push_ribbon_segment(
    out: &mut Vec<ViewportTriangle>,
    a: [f64; 3],
    b: [f64; 3],
    half_w: f64,
    color: [f32; 4],
) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if !len.is_finite() || len <= 1e-9 {
        return;
    }
    let up = if d[2].abs() < 0.9 * len {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let cx = d[1] * up[2] - d[2] * up[1];
    let cy = d[2] * up[0] - d[0] * up[2];
    let cz = d[0] * up[1] - d[1] * up[0];
    let clen = (cx * cx + cy * cy + cz * cz).sqrt();
    if !clen.is_finite() || clen <= 1e-12 {
        return;
    }
    let s = half_w / clen;
    let off = [cx * s, cy * s, cz * s];
    let q = [
        [a[0] + off[0], a[1] + off[1], a[2] + off[2]],
        [b[0] + off[0], b[1] + off[1], b[2] + off[2]],
        [b[0] - off[0], b[1] - off[1], b[2] - off[2]],
        [a[0] - off[0], a[1] - off[1], a[2] - off[2]],
    ]
    .map(|v| [v[0] as f32, v[1] as f32, v[2] as f32]);
    out.push(ViewportTriangle {
        positions: [q[0], q[1], q[2]],
        normals: None,
        color,
        face_index: None,
    });
    out.push(ViewportTriangle {
        positions: [q[0], q[2], q[3]],
        normals: None,
        color,
        face_index: None,
    });
}

const SYMMETRY_PLANE_COLOR: [f32; 4] = [0.15, 0.78, 0.92, 1.0];
const PIVOT_AXIS_COLORS: [[f32; 4]; 3] = [
    [0.95, 0.25, 0.22, 1.0],
    [0.22, 0.88, 0.32, 1.0],
    [0.24, 0.52, 0.96, 1.0],
];

fn append_symmetry_plane_overlay(
    out: &mut Vec<ViewportTriangle>,
    plane: &oblikovati_model::surfacing::SymmetryPlane,
) {
    let n = plane.normal;
    let ref_axis = if n[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u_raw = [
        n[1] * ref_axis[2] - n[2] * ref_axis[1],
        n[2] * ref_axis[0] - n[0] * ref_axis[2],
        n[0] * ref_axis[1] - n[1] * ref_axis[0],
    ];
    let u_len = (u_raw[0] * u_raw[0] + u_raw[1] * u_raw[1] + u_raw[2] * u_raw[2]).sqrt();
    if !u_len.is_finite() || u_len <= 1e-12 {
        return;
    }
    let u = [u_raw[0] / u_len, u_raw[1] / u_len, u_raw[2] / u_len];
    let v = [
        n[1] * u[2] - n[2] * u[1],
        n[2] * u[0] - n[0] * u[2],
        n[0] * u[1] - n[1] * u[0],
    ];
    let ext = 5.0;
    let o = plane.origin;
    let corner = |su: f64, sv: f64| {
        [
            o[0] + u[0] * su + v[0] * sv,
            o[1] + u[1] * su + v[1] * sv,
            o[2] + u[2] * su + v[2] * sv,
        ]
    };
    let c0 = corner(-ext, -ext);
    let c1 = corner(ext, -ext);
    let c2 = corner(ext, ext);
    let c3 = corner(-ext, ext);
    let w = 0.06;
    push_ribbon_segment(out, c0, c1, w, SYMMETRY_PLANE_COLOR);
    push_ribbon_segment(out, c1, c2, w, SYMMETRY_PLANE_COLOR);
    push_ribbon_segment(out, c2, c3, w, SYMMETRY_PLANE_COLOR);
    push_ribbon_segment(out, c3, c0, w, SYMMETRY_PLANE_COLOR);
    push_ribbon_segment(out, corner(-ext, 0.0), corner(ext, 0.0), w * 0.7, SYMMETRY_PLANE_COLOR);
    push_ribbon_segment(out, corner(0.0, -ext), corner(0.0, ext), w * 0.7, SYMMETRY_PLANE_COLOR);
}

fn append_pivot_marker_overlay(
    out: &mut Vec<ViewportTriangle>,
    pivot: oblikovati_model::surfacing::ObjectPivot,
) {
    let o = pivot.origin;
    let len = 1.8;
    let w = 0.07;
    for (axis, color) in [pivot.x_axis, pivot.y_axis, pivot.z_axis]
        .into_iter()
        .zip(PIVOT_AXIS_COLORS)
    {
        let end = [o[0] + axis[0] * len, o[1] + axis[1] * len, o[2] + axis[2] * len];
        push_ribbon_segment(out, o, end, w, color);
    }
}

impl_desktop_owner! {
    /// Append green isoparm wireframes, CV markers, hull lines, committed 3D curves, and active
    /// interactive curve previews for surfacing features.
    pub(super) fn append_surfacing_viewport_overlays(&self, scene: &mut ViewportScene) {
        let (show_cvs, show_hulls) = self.surfacing_overlay_flags();
        let edit_cvs_active = self
            .surfacing_studio
            .active_session
            .as_ref()
            .is_some_and(|s| s.tool == oblikovati_gui::GuiSurfacingToolKind::EditCvs);
        let cfg = SurfacingViewportDisplayConfig {
            show_isoparms: self.surfacing_studio.show_isoparms,
            isoparm_display_spans: self.surfacing_studio.isoparm_display_spans,
            show_cvs: show_cvs || edit_cvs_active,
            show_hulls: show_hulls || edit_cvs_active,
        };
        if let Some(document) = self.files.workspace().active_document()
            && let Ok(session) = self.files.workspace().session(document)
        {
            for feature in session.snapshot().work_geometry.features() {
                if feature.suppressed() {
                    continue;
                }
                let PartFeatureDefinition::Surfacing(def) = feature.definition() else {
                    continue;
                };
                match def.operation() {
                    SurfacingOperation::Curve3D { curve, .. } => {
                        curve_viewport::append_curve_overlays(&mut scene.triangles, curve, cfg);
                    }
                    op if cfg.any_enabled() => {
                        for patch in extract_surfacing_patches(op) {
                            append_patch_overlays(&mut scene.triangles, &patch, cfg);
                        }
                    }
                    _ => {}
                }
            }
            if self.surfacing_studio.show_curvature_comb {
                diagnostics::append_curvature_comb_overlays(
                    &mut scene.triangles,
                    session.snapshot(),
                    self.surfacing_studio.diagnostic_shader_params.curvature_scale,
                );
            }
        }
        if let Some(active) = self.surfacing_studio.active_session.as_ref() {
            curve_viewport::append_active_curve_preview(&mut scene.triangles, active);
            if let Some(document) = self.files.workspace().active_document()
                && let Ok(session) = self.files.workspace().session(document)
            {
                preview::append_active_tool_preview(
                    &mut scene.triangles,
                    active,
                    session.snapshot(),
                    self.surfacing_studio.pivot.origin,
                    cfg,
                );
            }
        }
        if self.surfacing_studio.symmetry.enabled
            && !self.surfacing_studio.symmetry.display_suspended
        {
            append_symmetry_plane_overlay(
                &mut scene.triangles,
                &self.surfacing_studio.symmetry.plane,
            );
        }
        if self.surfacing_studio.show_pivot_marker {
            append_pivot_marker_overlay(&mut scene.triangles, self.surfacing_studio.pivot);
        }
    }

    /// Summarize the active (most recently committed) surfacing feature for the Control Panel.
    pub(super) fn active_surfacing_surface_info(&self) -> Option<GuiActiveSurfaceInfo> {
        let document = self.files.workspace().active_document()?;
        let session = self.files.workspace().session(document).ok()?;
        let feature = session
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .rev()
            .find(|f| {
                !f.suppressed() && matches!(f.definition(), PartFeatureDefinition::Surfacing(_))
            })?;
        let PartFeatureDefinition::Surfacing(def) = feature.definition() else {
            return None;
        };
        let patches = extract_surfacing_patches(def.operation());
        summarize_surface_info(feature.name(), &patches)
    }

    pub(super) fn center_surfacing_pivot(&mut self) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "center pivot: no active document".to_string())?;
        let center = self
            .compute_active_part_bounds_center(document)
            .unwrap_or([0.0; 3]);
        self.surfacing_studio.pivot = oblikovati_model::surfacing::ObjectPivot::at(center);
        self.surfacing_studio.show_pivot_marker = true;
        self.part_scenes.invalidate_presentation();
        self.set_studio_status(format!(
            "Pivot centered at ({:.2}, {:.2}, {:.2}).",
            center[0], center[1], center[2]
        ));
        Ok(true)
    }

    fn compute_active_part_bounds_center(&mut self, document: u64) -> Option<[f64; 3]> {
        let workspace = self.files.workspace();
        let session = workspace.session(document).ok()?;
        let guid = workspace.identity(document).ok()?.internal_name;
        let evaluation = self.part_scenes.current(session).ok()?;
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        let mut any = false;
        for (_, body) in evaluation.ordered_body_outputs() {
            let Ok(vertices) = body.vertex_positions(session.history(), guid) else {
                continue;
            };
            for point in vertices {
                any = true;
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(point[axis]);
                    hi[axis] = hi[axis].max(point[axis]);
                }
            }
        }
        any.then(|| {
            [
                0.5 * (lo[0] + hi[0]),
                0.5 * (lo[1] + hi[1]),
                0.5 * (lo[2] + hi[2]),
            ]
        })
    }
}
