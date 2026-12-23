// SPDX-License-Identifier: GPL-2.0-only
//! Surface trimming by 3D NURBS curve projection and surface-plane intersection
//! (Milestone M49 P2, #4253).

use super::TrimExtendError;
use super::cos::{CurveOnSurface2D, hypot2, project_curve_onto_surface};
use super::cos_intersect::surface_plane_intersection_cos;
use super::trim::{TrimKeepRegion, build_split_trimmed_body, trim_surface_with_uv_loop};
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;

const BOUNDARY_TOL: f64 = 1e-6;
const DEDUP_TOL: f64 = 1e-7;

/// Project a 3D `NurbsCurve3D` (open or closed) onto `patch` via [`project_curve_onto_surface`],
/// construct closed 2D UV trim loop(s), and emit a certified trimmed ADR-0044 [`BrepBodyModel`].
///
/// - When the projected UV curve is **closed**, `KeepInside` retains the interior of the loop,
///   `KeepOutside` punches the loop as a hole in the natural domain, and `Divide` returns both.
/// - When the projected UV curve is **open**, its endpoints are connected to the nearest UV
///   domain boundary edges, splitting the natural domain into two complementary trimmed faces:
///   `KeepInside` retains the left-hand side of the oriented curve, `KeepOutside` retains the
///   right-hand side, and `Divide` returns both faces.
///
/// Example:
/// ```ignore
/// let body = trim_surface_by_3d_curve(&patch, &curve, Some([0.0, 0.0, -1.0]), TrimKeepRegion::KeepInside)?;
/// ```ignore
pub fn trim_surface_by_3d_curve(
    patch: &NurbsSurfacePatch,
    curve_3d: &NurbsCurve3D,
    direction: Option<[f64; 3]>,
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    let cos = project_curve_onto_surface(curve_3d, patch, direction)?;
    trim_surface_by_cos(patch, &cos, keep, None)
}

/// Validate that a `CurveOnSurface2D` encloses a trimmable region on `patch` — either it is a
/// closed UV loop or both of its endpoints reach the surface UV domain boundary (`trim-surface-class-a-20`).
pub fn validate_cos_encloses_region(
    patch: &NurbsSurfacePatch,
    cos: &CurveOnSurface2D,
) -> Result<(), TrimExtendError> {
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let diag = (u_max - u_min)
        .hypot(v_max - v_min)
        .max(crate::tolerances::DIRECTION_TOL);
    let samples = (cos.control_points.len() * 2).clamp(32, 96);
    let uv_pts = sample_cos_uv(cos, patch, samples);
    if uv_pts.len() < 2 {
        return Err(TrimExtendError::InvalidInput(
            "Boundary does not enclose a region".into(),
        ));
    }
    let closure_tol = (1e-3 * diag).max(1e-4);
    let first = uv_pts[0];
    let last = *uv_pts.last().expect("non-empty");
    if uv_pts.len() >= 4 && hypot2(first, last) <= closure_tol {
        return Ok(());
    }
    let edge_tol = (1e-3 * diag).max(1e-4);
    let on_boundary = |p: [f64; 2]| {
        (p[0] - u_min).abs() <= edge_tol
            || (u_max - p[0]).abs() <= edge_tol
            || (p[1] - v_min).abs() <= edge_tol
            || (v_max - p[1]).abs() <= edge_tol
    };
    if on_boundary(first) && on_boundary(last) {
        return Ok(());
    }
    Err(TrimExtendError::InvalidInput(
        "Boundary does not enclose a region".into(),
    ))
}

/// Trim `patch` using an existing `CurveOnSurface2D`, refusing open curves that do not reach
/// the surface boundary at both ends (`trim-surface-class-a-20`).
pub fn trim_surface_by_cos_strict(
    patch: &NurbsSurfacePatch,
    cos: &CurveOnSurface2D,
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    validate_cos_encloses_region(patch, cos)?;
    trim_surface_by_cos(patch, cos, keep, None)
}

/// Intersect `patch` with the plane `(plane_origin, plane_normal)` via
/// [`surface_plane_intersection_cos`] and trim away the discarded side.
///
/// - When the intersection contour is **open** (crossing from boundary to boundary), `KeepInside`
///   retains the negative-normal (inside) side (`dot(P - origin, normal) <= 0`), `KeepOutside`
///   retains the positive-normal (outside) side (`dot(P - origin, normal) >= 0`), and `Divide`
///   returns `[inside_face, outside_face]`.
/// - When the intersection contour is **closed** (e.g. a horizontal slice through a dome),
///   `KeepInside` retains the enclosed region, `KeepOutside` punches it as a hole, and `Divide`
///   returns both.
///
/// Example:
/// ```ignore
/// let body = trim_surface_by_plane(&patch, [5.0, 0.0, 0.0], [1.0, 0.0, 0.0], TrimKeepRegion::KeepInside)?;
/// ```ignore
pub fn trim_surface_by_plane(
    patch: &NurbsSurfacePatch,
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    let n_unit =
        vec3::normalize(plane_normal, crate::tolerances::SINGULARITY_TOL).ok_or_else(|| {
            TrimExtendError::InvalidInput(format!(
                "plane normal {plane_normal:?}: must be non-zero"
            ))
        })?;
    let cos = surface_plane_intersection_cos(patch, plane_origin, n_unit)?;
    trim_surface_by_cos(patch, &cos, keep, Some((plane_origin, n_unit)))
}

fn trim_surface_by_cos(
    patch: &NurbsSurfacePatch,
    cos: &CurveOnSurface2D,
    keep: TrimKeepRegion,
    plane_side: Option<([f64; 3], [f64; 3])>,
) -> Result<BrepBodyModel, TrimExtendError> {
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let diag = (u_max - u_min)
        .hypot(v_max - v_min)
        .max(crate::tolerances::DIRECTION_TOL);
    let samples = (cos.control_points.len() * 2).clamp(32, 96);
    let uv_pts = sample_cos_uv(cos, patch, samples);
    if uv_pts.len() < 2 {
        return Err(TrimExtendError::InvalidInput(
            "projected UV curve collapsed to fewer than 2 distinct points".into(),
        ));
    }

    let closure_tol = (1e-3 * diag).max(1e-4);
    let is_closed =
        uv_pts.len() >= 4 && hypot2(uv_pts[0], *uv_pts.last().expect("non-empty")) <= closure_tol;
    if is_closed {
        let loop_pts = &uv_pts[..uv_pts.len() - 1];
        return trim_surface_with_uv_loop(patch, loop_pts, keep);
    }

    let (mut loop_a, mut loop_b) =
        split_uv_domain_with_open_curve(&uv_pts, u_min, u_max, v_min, v_max)?;
    if let Some((origin, normal)) = plane_side {
        let side_a = average_plane_signed_dist(patch, &loop_a, origin, normal);
        let side_b = average_plane_signed_dist(patch, &loop_b, origin, normal);
        // CAR-04: KeepInside (`loop_a`) retains the negative-normal (inside) half-space
        // `dot(P - origin, normal) <= 0`; KeepOutside (`loop_b`) retains the positive-normal side.
        if side_a > side_b {
            std::mem::swap(&mut loop_a, &mut loop_b);
        }
    }
    build_split_trimmed_body(patch, &loop_a, &loop_b, keep)
}

fn sample_cos_uv(cos: &CurveOnSurface2D, patch: &NurbsSurfacePatch, count: usize) -> Vec<[f64; 2]> {
    let (t0, t1) = cos.domain();
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let mut pts = Vec::with_capacity(count);
    for i in 0..count {
        let alpha = (i as f64) / ((count - 1) as f64);
        let uv = cos.eval(t0 + alpha * (t1 - t0));
        let clamped = [uv[0].clamp(u_min, u_max), uv[1].clamp(v_min, v_max)];
        if pts
            .last()
            .is_none_or(|prev| hypot2(clamped, *prev) > DEDUP_TOL)
        {
            pts.push(clamped);
        }
    }
    pts
}

fn average_plane_signed_dist(
    patch: &NurbsSurfacePatch,
    polygon: &[[f64; 2]],
    origin: [f64; 3],
    normal_unit: [f64; 3],
) -> f64 {
    if polygon.is_empty() {
        return 0.0;
    }
    let mut sum_u = 0.0;
    let mut sum_v = 0.0;
    for p in polygon {
        sum_u += p[0];
        sum_v += p[1];
    }
    let n = polygon.len() as f64;
    let c = patch.eval(sum_u / n, sum_v / n);
    let mut total = vec3::dot(vec3::sub(c, origin), normal_unit);
    for p in polygon {
        let pt = patch.eval(p[0], p[1]);
        total += vec3::dot(vec3::sub(pt, origin), normal_unit);
    }
    total / (n + 1.0)
}

type UvLoopPair = (Vec<[f64; 2]>, Vec<[f64; 2]>);

/// Split the rectangular UV domain `[u_min, u_max] x [v_min, v_max]` into two closed polygons
/// along an open UV polyline by connecting its endpoints to the nearest UV domain boundary.
fn split_uv_domain_with_open_curve(
    curve: &[[f64; 2]],
    u_min: f64,
    u_max: f64,
    v_min: f64,
    v_max: f64,
) -> Result<UvLoopPair, TrimExtendError> {
    let mut poly = Vec::with_capacity(curve.len() + 2);
    let (start_bnd, s_start) = snap_to_uv_boundary(curve[0], u_min, u_max, v_min, v_max);
    let (end_bnd, s_end) = snap_to_uv_boundary(
        *curve.last().expect("non-empty"),
        u_min,
        u_max,
        v_min,
        v_max,
    );

    if hypot2(start_bnd, end_bnd) <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(TrimExtendError::InvalidInput(
            "open trim curve endpoints snap to the same UV boundary point".into(),
        ));
    }

    poly.push(start_bnd);
    for &pt in curve {
        if hypot2(pt, *poly.last().expect("non-empty")) > DEDUP_TOL {
            poly.push(pt);
        }
    }
    if hypot2(end_bnd, *poly.last().expect("non-empty")) > DEDUP_TOL {
        poly.push(end_bnd);
    }

    let corners = [
        [u_min, v_min], // s = 0.0 (also 4.0)
        [u_max, v_min], // s = 1.0
        [u_max, v_max], // s = 2.0
        [u_min, v_max], // s = 3.0
    ];

    let mut loop_a = poly.clone();
    append_ccw_boundary_corners(&mut loop_a, s_end, s_start, &corners);

    let mut loop_b: Vec<[f64; 2]> = poly.into_iter().rev().collect();
    append_ccw_boundary_corners(&mut loop_b, s_start, s_end, &corners);

    Ok((loop_a, loop_b))
}

/// Project a UV point onto the nearest edge of `[u_min, u_max] x [v_min, v_max]`, returning
/// `(boundary_point, ccw_perimeter_param)` where `s in [0, 4)`.
fn snap_to_uv_boundary(
    pt: [f64; 2],
    u_min: f64,
    u_max: f64,
    v_min: f64,
    v_max: f64,
) -> ([f64; 2], f64) {
    let du = (u_max - u_min).max(crate::tolerances::SINGULARITY_TOL);
    let dv = (v_max - v_min).max(crate::tolerances::SINGULARITY_TOL);
    let u = pt[0].clamp(u_min, u_max);
    let v = pt[1].clamp(v_min, v_max);

    let candidates = [
        ((v - v_min).abs(), [u, v_min], (u - u_min) / du),
        ((u_max - u).abs(), [u_max, v], 1.0 + (v - v_min) / dv),
        ((v_max - v).abs(), [u, v_max], 2.0 + (u_max - u) / du),
        ((u - u_min).abs(), [u_min, v], 3.0 + (v_max - v) / dv),
    ];
    let mut best = candidates[0];
    for c in candidates.iter().skip(1) {
        if c.0 < best.0 {
            best = *c;
        }
    }
    (best.1, best.2.rem_euclid(4.0))
}

/// Append all rectangle corners encountered while walking CCW along the UV boundary strictly
/// from perimeter parameter `s_from` to `s_to` (modulo 4).
fn append_ccw_boundary_corners(
    out: &mut Vec<[f64; 2]>,
    s_from: f64,
    s_to: f64,
    corners: &[[f64; 2]; 4],
) {
    let mut dist = (s_to - s_from).rem_euclid(4.0);
    if dist < BOUNDARY_TOL {
        dist = 4.0;
    }
    // Check corners at integer parameters 0, 1, 2, 3 (and wrapped +4).
    let mut steps: Vec<(f64, [f64; 2])> = Vec::with_capacity(4);
    for (idx, &corner) in corners.iter().enumerate() {
        let c_param = idx as f64;
        let delta = (c_param - s_from).rem_euclid(4.0);
        if delta > BOUNDARY_TOL && delta < dist - BOUNDARY_TOL {
            steps.push((delta, corner));
        }
    }
    steps.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, corner) in steps {
        if out
            .last()
            .is_none_or(|prev| hypot2(corner, *prev) > DEDUP_TOL)
        {
            out.push(corner);
        }
    }
}
