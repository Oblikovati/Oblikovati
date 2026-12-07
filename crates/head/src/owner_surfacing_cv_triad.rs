// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D CV Micro-Triad (`U/V/N` + `X/Y/Z`), live CV dragging (curves in-place &
//! surfaces via non-destructive `CvSculpt` with Undo/Redo), and Curve Endpoint Snapping
//! (Wave 5; #4249, #4250, #4255, #4261).

use super::curve_cv_edit::{build_edited_curve_definition, find_curve3d_edit_target};
use super::session_ops::find_cv_sculpt_target_ref;
use super::tools::{SurfacingToolSession, next_surfacing_feature_name};
use crate::owner::surfacing_viewport::{
    emit_3d_arrow_pub, intersect_ray_with_plane_pub, push_ribbon_segment,
};
use oblikovati_gui::GuiSurfacingToolKind;
use oblikovati_model::{
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            CvSculptOffset, SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingInputRefs,
            SurfacingOperation, local_cv_uvn_frame, resolve_surface_ref,
        },
    },
    history::DocumentSnapshot,
    surfacing::NurbsCurve3D,
    vec3,
};
use oblikovati_viewport::ViewportTriangle;

/// Red `U / X` axis arrow color for the 3D CV Micro-Triad in linear RGBA.
pub const SURFACING_CV_TRIAD_U_COLOR: [f32; 4] = [0.96, 0.22, 0.20, 1.0];
/// Green `V / Y` axis arrow color for the 3D CV Micro-Triad in linear RGBA.
pub const SURFACING_CV_TRIAD_V_COLOR: [f32; 4] = [0.18, 0.88, 0.30, 1.0];
/// Blue `N / Z` axis arrow color for the 3D CV Micro-Triad in linear RGBA.
pub const SURFACING_CV_TRIAD_N_COLOR: [f32; 4] = [0.22, 0.56, 0.98, 1.0];
/// Bright white-gold anchor cross color at the selected CV origin.
pub const SURFACING_CV_TRIAD_ANCHOR_COLOR: [f32; 4] = [1.0, 0.96, 0.55, 1.0];

/// Default 3D snap tolerance (cm) for Curve Endpoint Snapping in `CvCurve` and `EditPointCurve`.
pub const CURVE_ENDPOINT_SNAP_TOL_CM: f64 = 0.25;

const FRAME_EPS: f64 = 1e-10;
const WORLD_AXES: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// Anchored 3D CV Micro-Triad frame (`origin`, 3 unit axes, and arrow length scale).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::owner) struct CvTriadFrame {
    pub origin: [f64; 3],
    pub axes: [[f64; 3]; 3],
    pub length: f64,
}

/// Resolve the selected CV Micro-Triad frame for an active `EditCvs` session.
pub(in crate::owner) fn resolve_selected_cv_triad(
    snapshot: &DocumentSnapshot,
    session: &SurfacingToolSession,
    selected: Option<FeatureId>,
    local_axes_active: bool,
) -> Option<CvTriadFrame> {
    if session.tool != GuiSurfacingToolKind::EditCvs {
        return None;
    }
    let u_index = param_usize(session, "u_index");
    let v_index = param_usize(session, "v_index");

    let picked_surface = session
        .picked_inputs
        .iter()
        .find(|p| matches!(p, SurfacingGeometryRef::SurfaceBody { .. }));
    if let Some(surf_ref) = picked_surface
        && let Ok(patch) = resolve_surface_ref(snapshot, surf_ref)
    {
        return Some(surface_cv_triad(
            &patch,
            u_index,
            v_index,
            local_axes_active,
        ));
    }

    let fallback_surf = find_cv_sculpt_target_ref(snapshot, selected);
    if let Some(curve_target) = find_curve3d_edit_target(
        snapshot,
        &session.picked_inputs,
        selected,
        fallback_surf.is_none(),
    ) {
        return curve_cv_triad(&curve_target.curve, u_index, local_axes_active);
    }

    if let Some(surf_ref) = fallback_surf
        && let Ok(patch) = resolve_surface_ref(snapshot, &surf_ref)
    {
        return Some(surface_cv_triad(
            &patch,
            u_index,
            v_index,
            local_axes_active,
        ));
    }
    None
}

/// Emit the visible 3D CV Micro-Triad (red `U/X`, green `V/Y`, blue `N/Z` arrows + anchor)
/// anchored at the selected CV when `Edit CVs` is active.
pub(in crate::owner) fn append_cv_micro_triad(
    out: &mut Vec<ViewportTriangle>,
    snapshot: &DocumentSnapshot,
    session: &SurfacingToolSession,
    selected: Option<FeatureId>,
    local_axes_active: bool,
) {
    let Some(triad) = resolve_selected_cv_triad(snapshot, session, selected, local_axes_active)
    else {
        return;
    };
    let colors = [
        SURFACING_CV_TRIAD_U_COLOR,
        SURFACING_CV_TRIAD_V_COLOR,
        SURFACING_CV_TRIAD_N_COLOR,
    ];
    for (axis, color) in triad.axes.into_iter().zip(colors) {
        emit_3d_arrow_pub(out, triad.origin, axis, triad.length, color);
    }
    let cross_r = (triad.length * 0.18).clamp(0.06, 0.25);
    let cross_w = (cross_r * 0.22).clamp(0.015, 0.05);
    for axis in 0..3 {
        let mut a = triad.origin;
        let mut b = triad.origin;
        a[axis] -= cross_r;
        b[axis] += cross_r;
        push_ribbon_segment(out, a, b, cross_w, SURFACING_CV_TRIAD_ANCHOR_COLOR);
    }
}

/// Snap a 3D point to the closest existing authored curve or sketch endpoint within `tol` (cm).
pub(in crate::owner) fn snap_point_to_existing_endpoint(
    snapshot: &DocumentSnapshot,
    point: [f64; 3],
    tol: f64,
) -> Option<([f64; 3], String)> {
    if !tol.is_finite() || tol <= 0.0 || !point.iter().all(|v| v.is_finite()) {
        return None;
    }
    let tol_sq = tol * tol;
    let mut best: Option<(f64, [f64; 3], String)> = None;
    let mut consider = |candidate: [f64; 3], label: String| {
        if !candidate.iter().all(|v| v.is_finite()) {
            return;
        }
        let d = vec3::sub(candidate, point);
        let d_sq = vec3::dot(d, d);
        if d_sq <= tol_sq && best.as_ref().is_none_or(|(b, _, _)| d_sq < *b) {
            best = Some((d_sq, candidate, label));
        }
    };

    for feature in snapshot.work_geometry.features() {
        if feature.suppressed() {
            continue;
        }
        let PartFeatureDefinition::Surfacing(def) = feature.definition() else {
            continue;
        };
        let SurfacingOperation::Curve3D { curve, .. } = def.operation() else {
            continue;
        };
        let (t0, t1) = curve.domain();
        consider(curve.eval(t0), format!("{} Start", feature.name()));
        consider(curve.eval(t1), format!("{} End", feature.name()));
    }

    let wg_eval = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .ok();
    let resolver = wg_eval
        .as_ref()
        .map(|e| e as &dyn oblikovati_model::document_sketch::SketchPlaneResolver);
    for sketch in snapshot.sketches.sketches() {
        let Ok(plane) = sketch.plane(resolver) else {
            continue;
        };
        for (idx, pt) in sketch.geometry().points().iter().enumerate() {
            if let Ok(world) = plane.to_model(pt.position) {
                consider(world, format!("{} Pt{}", sketch.name(), idx + 1));
            }
        }
    }

    best.map(|(_, pt, label)| (pt, label))
}

fn param_usize(session: &SurfacingToolSession, key: &str) -> usize {
    session
        .params
        .get(key)
        .copied()
        .filter(|v| v.is_finite())
        .map_or(0, |v| v.round().max(0.0) as usize)
}

fn curve_cv_triad(
    curve: &NurbsCurve3D,
    u_index: usize,
    local_axes_active: bool,
) -> Option<CvTriadFrame> {
    let n = curve.control_points.len();
    if n == 0 {
        return None;
    }
    let idx = u_index.min(n - 1);
    let origin = curve.control_points[idx];
    let axes = if local_axes_active && n >= 2 {
        let a = curve.control_points[idx.saturating_sub(1)];
        let b = curve.control_points[(idx + 1).min(n - 1)];
        let u_ax = vec3::normalize(vec3::sub(b, a), FRAME_EPS).unwrap_or(WORLD_AXES[0]);
        let hint = if u_ax[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let v_ax = vec3::normalize(vec3::cross(hint, u_ax), FRAME_EPS).unwrap_or(WORLD_AXES[1]);
        let n_ax = vec3::normalize(vec3::cross(u_ax, v_ax), FRAME_EPS).unwrap_or(WORLD_AXES[2]);
        [u_ax, v_ax, n_ax]
    } else {
        WORLD_AXES
    };
    let diag = bounding_diag(&curve.control_points);
    Some(CvTriadFrame {
        origin,
        axes,
        length: (diag * 0.14).clamp(0.45, 2.5),
    })
}

fn surface_cv_triad(
    patch: &oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch,
    u_index: usize,
    v_index: usize,
    local_axes_active: bool,
) -> CvTriadFrame {
    let u_clamped = u_index.min(patch.poles_u().saturating_sub(1));
    let v_clamped = v_index.min(patch.poles_v().saturating_sub(1));
    let origin = patch.cv_grid[u_clamped][v_clamped];
    let axes = if local_axes_active {
        let (eu, ev, en) = local_cv_uvn_frame(patch, u_clamped, v_clamped);
        [eu, ev, en]
    } else {
        WORLD_AXES
    };
    let flat: Vec<[f64; 3]> = patch.cv_grid.iter().flatten().copied().collect();
    let diag = bounding_diag(&flat);
    CvTriadFrame {
        origin,
        axes,
        length: (diag * 0.14).clamp(0.45, 2.5),
    }
}

fn bounding_diag(pts: &[[f64; 3]]) -> f64 {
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
    let d = vec3::sub(hi, lo);
    let diag = vec3::norm(d);
    if diag.is_finite() && diag > 1e-6 {
        diag
    } else {
        4.0
    }
}

/// Exact 3x3 Cramer's rule inversion of `e_u * du + e_v * dv + e_n * dn = world_delta`.
fn world_delta_to_uvn(
    world_delta: [f64; 3],
    (eu, ev, en): ([f64; 3], [f64; 3], [f64; 3]),
) -> [f64; 3] {
    let cross_vn = vec3::cross(ev, en);
    let det = vec3::dot(eu, cross_vn);
    if det.is_finite() && det.abs() > FRAME_EPS {
        let du = vec3::dot(world_delta, cross_vn) / det;
        let dv = vec3::dot(eu, vec3::cross(world_delta, en)) / det;
        let dn = vec3::dot(eu, vec3::cross(ev, world_delta)) / det;
        [du, dv, dn]
    } else {
        [
            vec3::dot(world_delta, eu),
            vec3::dot(world_delta, ev),
            vec3::dot(world_delta, en),
        ]
    }
}

impl_desktop_owner! {
    /// Interactively drag the currently selected CV by `delta_world` (with optional triad axis lock
    /// `Some(0)` = `U/X`, `Some(1)` = `V/Y`, `Some(2)` = `N/Z`), updating curves in place or
    /// committing a non-destructive `CvSculpt` on surfaces with live viewport refresh and Undo/Redo.
    pub(super) fn drag_selected_cv(
        &mut self,
        delta_world: [f64; 3],
        axis_lock: Option<u8>,
    ) -> Result<bool, String> {
        if !delta_world.iter().all(|v| v.is_finite()) {
            return Err(format!(
                "drag selected CV: displacement {delta_world:?} must be finite"
            ));
        }
        if let Some(axis) = axis_lock
            && axis > 2
        {
            return Err(format!("drag selected CV: invalid axis_lock {axis} (expected 0..=2)"));
        }
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "drag selected CV: no active document".to_string())?;
        let session_snapshot = self
            .surfacing_studio
            .active_session
            .as_ref()
            .filter(|s| s.tool == GuiSurfacingToolKind::EditCvs)
            .cloned()
            .ok_or_else(|| "drag selected CV: Edit CVs tool is not active".to_string())?;
        let local_axes = self.surfacing_studio.local_axes_active;
        let u_index = param_usize(&session_snapshot, "u_index");
        let v_index = param_usize(&session_snapshot, "v_index");

        enum DragPlan {
            Curve(FeatureId, String, usize, SurfacingFeatureDefinition),
            Surface(String, usize, usize, SurfacingFeatureDefinition),
        }

        let plan = {
            let doc_session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let snapshot = doc_session.snapshot();
            let selected = doc_session.selected_browser_feature();
            let triad = resolve_selected_cv_triad(snapshot, &session_snapshot, selected, local_axes)
                .ok_or_else(|| {
                    "drag selected CV: no target curve or surface CV available".to_string()
                })?;
            let effective_world = match axis_lock {
                Some(idx) => {
                    let axis = triad.axes[idx as usize];
                    vec3::scale(axis, vec3::dot(delta_world, axis))
                }
                None => delta_world,
            };

            let picked_surface = session_snapshot
                .picked_inputs
                .iter()
                .find(|p| matches!(p, SurfacingGeometryRef::SurfaceBody { .. }))
                .cloned();
            let fallback_surface = find_cv_sculpt_target_ref(snapshot, selected);

            if picked_surface.is_none()
                && let Some(curve_target) = find_curve3d_edit_target(
                    snapshot,
                    &session_snapshot.picked_inputs,
                    selected,
                    fallback_surface.is_none(),
                )
            {
                let cv_idx = u_index.min(curve_target.curve.control_points.len().saturating_sub(1));
                let def = build_edited_curve_definition(&curve_target, cv_idx, effective_world)?;
                DragPlan::Curve(curve_target.feature_id, curve_target.feature_name, cv_idx, def)
            } else {
                let target_ref = picked_surface
                    .or(fallback_surface)
                    .ok_or_else(|| "drag selected CV: no target surface feature".to_string())?;
                let base_surface = resolve_surface_ref(snapshot, &target_ref)?;
                let u_clamped = u_index.min(base_surface.poles_u().saturating_sub(1));
                let v_clamped = v_index.min(base_surface.poles_v().saturating_sub(1));
                let delta_uvn = world_delta_to_uvn(
                    effective_world,
                    local_cv_uvn_frame(&base_surface, u_clamped, v_clamped),
                );
                let mut refs = SurfacingInputRefs {
                    body_refs: vec![target_ref],
                    ..Default::default()
                };
                refs.bind_ids(snapshot);
                let op = SurfacingOperation::CvSculpt {
                    base_surface,
                    offsets: vec![CvSculptOffset {
                        u_index: u_clamped,
                        v_index: v_clamped,
                        delta_uvn,
                    }],
                };
                let def = SurfacingFeatureDefinition::new_with_refs(op, refs)?;
                let name = next_surfacing_feature_name(snapshot, "CvSculpt");
                DragPlan::Surface(name, u_clamped, v_clamped, def)
            }
        };

        match plan {
            DragPlan::Curve(feature_id, name, cv_index, definition) => {
                self.files
                    .commands(document)
                    .map_err(|cause| cause.to_string())?
                    .run("Drag Curve CV", |snapshot, _| {
                        snapshot
                            .edit_surfacing_feature(feature_id, definition)
                            .map_err(|cause| oblikovati_api::Error(cause.to_string()))
                    })
                    .map_err(|cause| cause.to_string())?;
                self.set_studio_status(format!("Dragged CV {cv_index} on curve '{name}'."));
            }
            DragPlan::Surface(name, u_index, v_index, definition) => {
                self.files
                    .commands(document)
                    .map_err(|cause| cause.to_string())?
                    .run("Drag Surface CV", |snapshot, ids| {
                        snapshot
                            .create_surfacing_feature(&name, definition, ids)
                            .map_err(|cause| oblikovati_api::Error(cause.to_string()))
                    })
                    .map_err(|cause| cause.to_string())?;
                self.set_studio_status(format!(
                    "Dragged surface CV ({u_index}, {v_index}) -> '{name}'."
                ));
            }
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    /// Viewport pointer-drag hook: project two consecutive viewport rays onto the drag plane
    /// passing through the selected CV Micro-Triad and apply `drag_selected_cv`.
    pub fn drag_surfacing_cv_by_ray(
        &mut self,
        document: u64,
        prev_ray: [[f64; 3]; 2],
        curr_ray: [[f64; 3]; 2],
        axis_lock: Option<u8>,
    ) -> Result<bool, String> {
        if self.files.workspace().active_document() != Some(document) {
            return Ok(false);
        }
        let Some(active) = self.surfacing_studio.active_session.as_ref() else {
            return Ok(false);
        };
        if active.tool != GuiSurfacingToolKind::EditCvs {
            return Ok(false);
        }
        let triad = {
            let doc_session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            resolve_selected_cv_triad(
                doc_session.snapshot(),
                active,
                doc_session.selected_browser_feature(),
                self.surfacing_studio.local_axes_active,
            )
        };
        let Some(triad) = triad else {
            return Ok(false);
        };
        let plane_normal = match axis_lock {
            Some(2) => triad.axes[0],
            _ => triad.axes[2],
        };
        let p0 = intersect_ray_with_plane_pub(prev_ray, triad.origin, plane_normal);
        let p1 = intersect_ray_with_plane_pub(curr_ray, triad.origin, plane_normal);
        let delta_world = vec3::sub(p1, p0);
        self.drag_selected_cv(delta_world, axis_lock)
    }
}

#[cfg(test)]
#[path = "owner_surfacing_cv_triad_tests.rs"]
mod tests;
