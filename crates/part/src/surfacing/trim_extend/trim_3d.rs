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
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    let uv_pts = sample_cos_uv(cos, patch, (cos.control_points.len() * 2).clamp(32, 96));
    if uv_pts.len() < 2 {
        return Err(TrimExtendError::InvalidInput(
            "projected UV curve collapsed to fewer than 2 distinct points".into(),
        ));
    }
    if is_closed_uv_pts(&uv_pts, (u1 - u0).hypot(v1 - v0)) {
        return trim_surface_with_uv_loop(patch, &uv_pts[..uv_pts.len() - 1], keep);
    }
    let (mut la, mut lb) = split_uv_domain_with_open_curve(&uv_pts, (u0, u1), (v0, v1))?;
    orient_plane_split(patch, &mut la, &mut lb, plane_side);
    build_split_trimmed_body(patch, &la, &lb, keep)
}

fn orient_plane_split(
    patch: &NurbsSurfacePatch,
    loop_a: &mut Vec<[f64; 2]>,
    loop_b: &mut Vec<[f64; 2]>,
    plane_side: Option<([f64; 3], [f64; 3])>,
) {
    if let Some((o, n)) = plane_side
        && average_plane_signed_dist(patch, loop_a, o, n)
            > average_plane_signed_dist(patch, loop_b, o, n)
    {
        std::mem::swap(loop_a, loop_b);
    }
}

fn is_closed_uv_pts(uv_pts: &[[f64; 2]], raw_diag: f64) -> bool {
    let diag = raw_diag.max(crate::tolerances::DIRECTION_TOL);
    let tol = (1e-3 * diag).max(1e-4);
    uv_pts.len() >= 4 && hypot2(uv_pts[0], *uv_pts.last().expect("non-empty")) <= tol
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
    let n = polygon.len() as f64;
    let sum_u: f64 = polygon.iter().map(|p| p[0]).sum();
    let sum_v: f64 = polygon.iter().map(|p| p[1]).sum();
    let signed = |u, v| vec3::dot(vec3::sub(patch.eval(u, v), origin), normal_unit);
    let total =
        signed(sum_u / n, sum_v / n) + polygon.iter().map(|p| signed(p[0], p[1])).sum::<f64>();
    total / (n + 1.0)
}

type UvLoopPair = (Vec<[f64; 2]>, Vec<[f64; 2]>);

/// Split the rectangular UV domain `[u_min, u_max] x [v_min, v_max]` into two closed polygons
/// along an open UV polyline by connecting its endpoints to the nearest UV domain boundary.
fn split_uv_domain_with_open_curve(
    curve: &[[f64; 2]],
    (u0, u1): (f64, f64),
    (v0, v1): (f64, f64),
) -> Result<UvLoopPair, TrimExtendError> {
    let (sb, ss) = snap_to_uv_boundary(curve[0], (u0, u1), (v0, v1));
    let (eb, se) = snap_to_uv_boundary(*curve.last().expect("non-empty"), (u0, u1), (v0, v1));
    if hypot2(sb, eb) <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(TrimExtendError::InvalidInput(
            "open trim curve endpoints snap to the same UV boundary point".into(),
        ));
    }
    let poly = build_snapped_polyline(curve, sb, eb);
    let corners = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    let mut loop_a = poly.clone();
    append_ccw_boundary_corners(&mut loop_a, se, ss, &corners);
    let mut loop_b: Vec<_> = poly.into_iter().rev().collect();
    append_ccw_boundary_corners(&mut loop_b, ss, se, &corners);
    Ok((loop_a, loop_b))
}

fn build_snapped_polyline(
    curve: &[[f64; 2]],
    start_bnd: [f64; 2],
    end_bnd: [f64; 2],
) -> Vec<[f64; 2]> {
    let mut poly = Vec::with_capacity(curve.len() + 2);
    poly.push(start_bnd);
    for &pt in curve.iter().chain(std::iter::once(&end_bnd)) {
        if hypot2(pt, *poly.last().expect("non-empty")) > DEDUP_TOL {
            poly.push(pt);
        }
    }
    poly
}

/// Project a UV point onto the nearest edge of `[u_min, u_max] x [v_min, v_max]`, returning
/// `(boundary_point, ccw_perimeter_param)` where `s in [0, 4)`.
fn snap_to_uv_boundary(
    pt: [f64; 2],
    (u0, u1): (f64, f64),
    (v0, v1): (f64, f64),
) -> ([f64; 2], f64) {
    let tol = crate::tolerances::SINGULARITY_TOL;
    let (du, dv) = ((u1 - u0).max(tol), (v1 - v0).max(tol));
    let (u, v) = (pt[0].clamp(u0, u1), pt[1].clamp(v0, v1));
    let candidates = [
        ((v - v0).abs(), [u, v0], (u - u0) / du),
        ((u1 - u).abs(), [u1, v], 1.0 + (v - v0) / dv),
        ((v1 - v).abs(), [u, v1], 2.0 + (u1 - u) / du),
        ((u - u0).abs(), [u0, v], 3.0 + (v1 - v) / dv),
    ];
    let best = candidates
        .into_iter()
        .reduce(|a, b| if b.0 < a.0 { b } else { a })
        .expect("4");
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
    let raw = (s_to - s_from).rem_euclid(4.0);
    let dist = if raw < BOUNDARY_TOL { 4.0 } else { raw };
    let mut steps: Vec<_> = corners
        .iter()
        .enumerate()
        .map(|(i, &c)| ((i as f64 - s_from).rem_euclid(4.0), c))
        .filter(|&(d, _)| d > BOUNDARY_TOL && d < dist - BOUNDARY_TOL)
        .collect();
    steps.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, c) in steps {
        super::uv_poly::push_dedup(out, c);
    }
}
