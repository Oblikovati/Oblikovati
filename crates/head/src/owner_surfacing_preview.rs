// SPDX-License-Identifier: GPL-2.0-only
//! Live shaded/isoparm viewport preview and 3D manipulator cues (fillet normal-sector arrows,
//! trim Keep/Remove region tint, extend edge arrow) for active Class-A surfacing tool sessions
//! (M49 Unified Surfacing UX, #4248, #4251, #4255).

use super::{
    SurfacingViewportDisplayConfig, append_patch_overlays, extract_surfacing_patches,
    push_ribbon_segment,
};
use crate::owner::surfacing_studio::SurfacingToolSession;
use oblikovati_model::{
    feature::surfacing_feature::SurfacingOperation,
    history::DocumentSnapshot,
    surfacing::{
        primary_surfaces::NurbsSurfacePatch, symmetry::SurfaceBoundaryEdge,
        trim_extend::TrimKeepRegion,
    },
};
use oblikovati_viewport::ViewportTriangle;

/// Translucent shaded preview tint for active surfacing tool previews before `OK`.
pub const SURFACING_PREVIEW_SHADED_COLOR: [f32; 4] = [0.22, 0.72, 0.96, 0.48];
/// Cyan normal-sector arrow cue for `SurfaceFillet` Set A / Set B normal flip manipulators.
pub const SURFACING_FILLET_ARROW_COLOR: [f32; 4] = [0.06, 0.92, 1.0, 1.0];
/// Translucent green Keep region tint cue for `TrimSurface` previews.
pub const SURFACING_TRIM_KEEP_COLOR: [f32; 4] = [0.16, 0.86, 0.36, 0.46];
/// Translucent red Remove region tint cue for `TrimSurface` previews.
pub const SURFACING_TRIM_REMOVE_COLOR: [f32; 4] = [0.94, 0.24, 0.22, 0.38];
/// Bright teal boundary extension arrow cue for `ExtendSurface` previews.
pub const SURFACING_EXTEND_ARROW_COLOR: [f32; 4] = [0.12, 0.96, 0.82, 1.0];

const PREVIEW_GRID_STEPS: usize = 8;

/// Build and append live shaded preview triangles, isoparms, 3D CV Micro-Triad, and manipulator
/// cues for `session`.
pub(super) fn append_active_tool_preview(
    out: &mut Vec<ViewportTriangle>,
    session: &SurfacingToolSession,
    snapshot: &DocumentSnapshot,
    selected_feature: Option<oblikovati_model::feature::FeatureId>,
    local_axes_active: bool,
    origin: [f64; 3],
    cfg: SurfacingViewportDisplayConfig,
) {
    if session.tool == oblikovati_gui::GuiSurfacingToolKind::EditCvs {
        crate::owner::surfacing_studio::cv_triad::append_cv_micro_triad(
            out,
            snapshot,
            session,
            selected_feature,
            local_axes_active,
        );
    }
    if !session.can_accept() || session.is_point_placement_curve_tool() {
        return;
    }
    let Ok(def) = session.build_definition_from_snapshot(snapshot, origin) else {
        return;
    };
    let op = def.operation();
    let edit_cvs = session.tool == oblikovati_gui::GuiSurfacingToolKind::EditCvs;
    let preview_cfg = SurfacingViewportDisplayConfig {
        show_isoparms: true,
        isoparm_display_spans: cfg.isoparm_display_spans.max(2),
        show_cvs: cfg.show_cvs || edit_cvs,
        show_hulls: cfg.show_hulls || edit_cvs,
    };

    if let SurfacingOperation::Curve3D { curve, .. } = op {
        super::curve_viewport::append_curve_overlays(out, curve, preview_cfg);
        return;
    }

    let patches = extract_surfacing_patches(op);
    for patch in &patches {
        emit_shaded_patch(out, patch, SURFACING_PREVIEW_SHADED_COLOR, 0.0);
        append_patch_overlays(out, patch, preview_cfg);
    }

    append_manipulator_cues(out, op);
}

fn append_manipulator_cues(out: &mut Vec<ViewportTriangle>, op: &SurfacingOperation) {
    match op {
        SurfacingOperation::SurfaceFillet { spec } => {
            emit_surface_normal_arrow(
                out,
                &spec.surface_a,
                spec.flip_normal_a,
                spec.radius,
                SURFACING_FILLET_ARROW_COLOR,
            );
            emit_surface_normal_arrow(
                out,
                &spec.surface_b,
                spec.flip_normal_b,
                spec.radius,
                SURFACING_FILLET_ARROW_COLOR,
            );
        }
        SurfacingOperation::TrimSurface {
            base_surface, keep, ..
        } => {
            emit_trim_region_cues(out, base_surface, *keep);
        }
        SurfacingOperation::ExtendSurface {
            base_surface,
            edge,
            distance,
            ..
        } => {
            emit_extend_edge_arrow(out, base_surface, *edge, distance.unwrap_or(1.5));
        }
        _ => {}
    }
}

fn emit_shaded_patch(
    out: &mut Vec<ViewportTriangle>,
    patch: &NurbsSurfacePatch,
    color: [f32; 4],
    normal_offset: f64,
) {
    emit_shaded_patch_subregion(out, patch, (0.0, 1.0), (0.0, 1.0), color, normal_offset);
}

fn emit_shaded_patch_subregion(
    out: &mut Vec<ViewportTriangle>,
    patch: &NurbsSurfacePatch,
    u_frac: (f64, f64),
    v_frac: (f64, f64),
    color: [f32; 4],
    normal_offset: f64,
) {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let n = PREVIEW_GRID_STEPS;
    let mut pts = vec![vec![[0.0f32; 3]; n + 1]; n + 1];
    let mut nrms = vec![vec![[0.0f32, 0.0, 1.0]; n + 1]; n + 1];
    for iu in 0..=n {
        let fu = u_frac.0 + (u_frac.1 - u_frac.0) * (iu as f64 / n as f64);
        let u = u0 + fu * (u1 - u0);
        for iv in 0..=n {
            let fv = v_frac.0 + (v_frac.1 - v_frac.0) * (iv as f64 / n as f64);
            let v = v0 + fv * (v1 - v0);
            let p = patch.eval(u, v);
            let nr = patch.normal(u, v).unwrap_or([0.0, 0.0, 1.0]);
            pts[iu][iv] = [
                (p[0] + nr[0] * normal_offset) as f32,
                (p[1] + nr[1] * normal_offset) as f32,
                (p[2] + nr[2] * normal_offset) as f32,
            ];
            nrms[iu][iv] = [nr[0] as f32, nr[1] as f32, nr[2] as f32];
        }
    }
    for iu in 0..n {
        for iv in 0..n {
            let (p00, p10, p11, p01) = (
                pts[iu][iv],
                pts[iu + 1][iv],
                pts[iu + 1][iv + 1],
                pts[iu][iv + 1],
            );
            let (n00, n10, n11, n01) = (
                nrms[iu][iv],
                nrms[iu + 1][iv],
                nrms[iu + 1][iv + 1],
                nrms[iu][iv + 1],
            );
            out.push(ViewportTriangle {
                positions: [p00, p10, p11],
                normals: Some([n00, n10, n11]),
                color,
                face_index: None,
            });
            out.push(ViewportTriangle {
                positions: [p00, p11, p01],
                normals: Some([n00, n11, n01]),
                color,
                face_index: None,
            });
        }
    }
}

fn emit_surface_normal_arrow(
    out: &mut Vec<ViewportTriangle>,
    patch: &NurbsSurfacePatch,
    flip: bool,
    radius: f64,
    color: [f32; 4],
) {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let u_mid = 0.5 * (u0 + u1);
    let v_mid = 0.5 * (v0 + v1);
    let start = patch.eval(u_mid, v_mid);
    let raw_n = patch.normal(u_mid, v_mid).unwrap_or([0.0, 0.0, 1.0]);
    let sign = if flip { -1.0 } else { 1.0 };
    let dir = [raw_n[0] * sign, raw_n[1] * sign, raw_n[2] * sign];
    let arrow_len = (radius * 1.4).clamp(0.6, 4.0);
    emit_3d_arrow(out, start, dir, arrow_len, color);
}

fn emit_trim_region_cues(
    out: &mut Vec<ViewportTriangle>,
    base_surface: &NurbsSurfacePatch,
    keep: TrimKeepRegion,
) {
    let (left_color, right_color) = match keep {
        TrimKeepRegion::KeepInside => (SURFACING_TRIM_KEEP_COLOR, SURFACING_TRIM_REMOVE_COLOR),
        TrimKeepRegion::KeepOutside => (SURFACING_TRIM_REMOVE_COLOR, SURFACING_TRIM_KEEP_COLOR),
        TrimKeepRegion::Divide => (SURFACING_TRIM_KEEP_COLOR, SURFACING_TRIM_KEEP_COLOR),
    };
    emit_shaded_patch_subregion(
        out,
        base_surface,
        (0.1, 0.48),
        (0.1, 0.9),
        left_color,
        0.015,
    );
    emit_shaded_patch_subregion(
        out,
        base_surface,
        (0.52, 0.9),
        (0.1, 0.9),
        right_color,
        0.015,
    );
}

fn emit_extend_edge_arrow(
    out: &mut Vec<ViewportTriangle>,
    patch: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    distance: f64,
) {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let u_mid = 0.5 * (u0 + u1);
    let v_mid = 0.5 * (v0 + v1);
    let du = (u1 - u0) * 0.02;
    let dv = (v1 - v0) * 0.02;
    let (anchor, inner) = match edge {
        SurfaceBoundaryEdge::UMin => (patch.eval(u0, v_mid), patch.eval(u0 + du, v_mid)),
        SurfaceBoundaryEdge::UMax => (patch.eval(u1, v_mid), patch.eval(u1 - du, v_mid)),
        SurfaceBoundaryEdge::VMin => (patch.eval(u_mid, v0), patch.eval(u_mid, v0 + dv)),
        SurfaceBoundaryEdge::VMax => (patch.eval(u_mid, v1), patch.eval(u_mid, v1 - dv)),
    };
    let raw = [
        anchor[0] - inner[0],
        anchor[1] - inner[1],
        anchor[2] - inner[2],
    ];
    let len = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt();
    let dir = if len > 1e-9 {
        [raw[0] / len, raw[1] / len, raw[2] / len]
    } else {
        [1.0, 0.0, 0.0]
    };
    emit_3d_arrow(
        out,
        anchor,
        dir,
        distance.clamp(0.5, 6.0),
        SURFACING_EXTEND_ARROW_COLOR,
    );
}

pub(in crate::owner) fn emit_3d_arrow(
    out: &mut Vec<ViewportTriangle>,
    start: [f64; 3],
    dir: [f64; 3],
    length: f64,
    color: [f32; 4],
) {
    let tip = [
        start[0] + dir[0] * length,
        start[1] + dir[1] * length,
        start[2] + dir[2] * length,
    ];
    let half_w = (length * 0.035).clamp(0.02, 0.09);
    push_ribbon_segment(out, start, tip, half_w, color);

    let ref_up = if dir[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let side = [
        dir[1] * ref_up[2] - dir[2] * ref_up[1],
        dir[2] * ref_up[0] - dir[0] * ref_up[2],
        dir[0] * ref_up[1] - dir[1] * ref_up[0],
    ];
    let slen = (side[0] * side[0] + side[1] * side[1] + side[2] * side[2]).sqrt();
    if slen <= 1e-9 {
        return;
    }
    let s = [side[0] / slen, side[1] / slen, side[2] / slen];
    let head_back = length * 0.28;
    let head_wing = length * 0.16;
    let base = [
        tip[0] - dir[0] * head_back,
        tip[1] - dir[1] * head_back,
        tip[2] - dir[2] * head_back,
    ];
    let left = [
        base[0] + s[0] * head_wing,
        base[1] + s[1] * head_wing,
        base[2] + s[2] * head_wing,
    ];
    let right = [
        base[0] - s[0] * head_wing,
        base[1] - s[1] * head_wing,
        base[2] - s[2] * head_wing,
    ];
    push_ribbon_segment(out, tip, left, half_w * 0.9, color);
    push_ribbon_segment(out, tip, right, half_w * 0.9, color);
}

const PIVOT_AXIS_COLORS: [[f32; 4]; 3] = [
    [0.95, 0.25, 0.22, 1.0],
    [0.22, 0.88, 0.32, 1.0],
    [0.24, 0.52, 0.96, 1.0],
];

pub(super) fn append_pivot_marker_overlay(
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
        let end = [
            o[0] + axis[0] * len,
            o[1] + axis[1] * len,
            o[2] + axis[2] * len,
        ];
        push_ribbon_segment(out, o, end, w, color);
    }
}
