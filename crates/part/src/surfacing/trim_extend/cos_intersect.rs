// SPDX-License-Identifier: GPL-2.0-only
//! Surface-plane intersection tracing in UV space via Marching Squares + Newton-Raphson
//! zero-set refinement (Milestone M49 P2, #4253).

use super::TrimExtendError;
use super::cos::{CurveOnSurface2D, RESIDUAL_LIMIT, hypot2};
use super::cos_fit::fit_uv_bspline;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;

const NEWTON_TOL: f64 = 1e-11;
const MARCHING_GRID: usize = 32;

/// Trace the intersection curve of `patch` with the plane `(plane_origin, plane_normal)` in UV
/// space using marching-squares contour extraction followed by Newton-Raphson zero-set refinement.
///
/// Example:
/// ```ignore
/// let cos = surface_plane_intersection_cos(&patch, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0])?;
/// ```ignore
pub fn surface_plane_intersection_cos(
    patch: &NurbsSurfacePatch,
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
) -> Result<CurveOnSurface2D, TrimExtendError> {
    let n_unit = validate_plane(plane_origin, plane_normal)?;
    let segments = marching_squares_segments(patch, plane_origin, n_unit);
    if segments.is_empty() {
        return Err(TrimExtendError::NoIntersection(
            "plane does not intersect the NURBS surface patch".into(),
        ));
    }
    let chain = stitch_longest_chain(&segments);
    let refined = refine_chain(patch, plane_origin, n_unit, &chain)?;
    let resampled = resample_and_refine_plane_uv(patch, plane_origin, n_unit, &refined, 65);
    fit_and_verify_plane_cos(patch, plane_origin, n_unit, &resampled)
}

fn fit_and_verify_plane_cos(
    patch: &NurbsSurfacePatch,
    origin: [f64; 3],
    n_unit: [f64; 3],
    resampled: &[[f64; 2]],
) -> Result<CurveOnSurface2D, TrimExtendError> {
    let mut cos = fit_uv_bspline(resampled)?;
    let checks = (resampled.len() * 4).max(40);
    let max_err = plane_cos_residual(patch, &cos, origin, n_unit, checks);
    cos.max_3d_residual = max_err;
    if max_err >= RESIDUAL_LIMIT {
        return Err(TrimExtendError::SolverDidNotConverge(format!(
            "plane intersection residual {max_err:.3e} exceeded limit {RESIDUAL_LIMIT:.1e}"
        )));
    }
    Ok(cos)
}

fn validate_plane(origin: [f64; 3], normal: [f64; 3]) -> Result<[f64; 3], TrimExtendError> {
    if origin.iter().chain(normal.iter()).any(|c| !c.is_finite()) {
        return Err(TrimExtendError::InvalidInput(
            "plane origin and normal must have finite coordinates".into(),
        ));
    }
    vec3::normalize(normal, crate::tolerances::SINGULARITY_TOL).ok_or_else(|| {
        TrimExtendError::InvalidInput(format!("plane normal {normal:?}: must be non-zero"))
    })
}

fn refine_chain(
    patch: &NurbsSurfacePatch,
    origin: [f64; 3],
    n_unit: [f64; 3],
    chain: &[[f64; 2]],
) -> Result<Vec<[f64; 2]>, TrimExtendError> {
    let tol = crate::tolerances::FINE_NUMERIC_TOL;
    let mut refined = Vec::with_capacity(chain.len());
    for &uv in chain {
        let r = refine_plane_uv(patch, origin, n_unit, uv);
        if refined.last().is_none_or(|p| hypot2(r, *p) > tol) {
            refined.push(r);
        }
    }
    (refined.len() >= 2).then_some(refined).ok_or_else(|| {
        TrimExtendError::NoIntersection("plane intersection collapsed to a single point".into())
    })
}

fn plane_cos_residual(
    patch: &NurbsSurfacePatch,
    cos: &CurveOnSurface2D,
    origin: [f64; 3],
    n_unit: [f64; 3],
    checks: usize,
) -> f64 {
    let (t0, t1) = cos.domain();
    (0..=checks)
        .map(|i| {
            let [u, v] = cos.eval(t0 + (i as f64 / checks as f64) * (t1 - t0));
            signed_plane_dist(patch.eval(u, v), origin, n_unit).abs()
        })
        .fold(0.0_f64, f64::max)
}

/// Intersect `patch` with the plane `(plane_origin, plane_normal)` and lift the resulting
/// curve-on-surface into a 3D interpolated `NurbsCurve3D` of `degree` (clamped to valid bounds).
pub fn surface_plane_section_curve(
    patch: &NurbsSurfacePatch,
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
    degree: usize,
    samples: usize,
) -> Result<NurbsCurve3D, TrimExtendError> {
    let cos = surface_plane_intersection_cos(patch, plane_origin, plane_normal)?;
    let pts = sample_cos_3d(patch, &cos, samples.max(4));
    if pts.len() < 2 {
        return Err(TrimExtendError::NoIntersection(
            "plane section curve collapsed to a single 3D point".into(),
        ));
    }
    let eff_degree = degree.clamp(1, (pts.len() - 1).min(crate::surfacing::MAX_DEGREE));
    NurbsCurve3D::interpolate_edit_points(eff_degree, &pts).map_err(TrimExtendError::GeometryError)
}

fn sample_cos_3d(patch: &NurbsSurfacePatch, cos: &CurveOnSurface2D, count: usize) -> Vec<[f64; 3]> {
    let (t0, t1) = cos.domain();
    let mut pts: Vec<[f64; 3]> = Vec::with_capacity(count);
    for i in 0..count {
        let [u, v] = cos.eval(t0 + (i as f64 / (count - 1) as f64) * (t1 - t0));
        let p = patch.eval(u, v);
        if pts
            .last()
            .is_none_or(|prev| vec3::dist(p, *prev) > crate::tolerances::FINE_NUMERIC_TOL)
        {
            pts.push(p);
        }
    }
    pts
}

fn signed_plane_dist(p: [f64; 3], origin: [f64; 3], normal_unit: [f64; 3]) -> f64 {
    vec3::dot(vec3::sub(p, origin), normal_unit)
}

fn marching_squares_segments(
    patch: &NurbsSurfacePatch,
    origin: [f64; 3],
    normal_unit: [f64; 3],
) -> Vec<([f64; 2], [f64; 2])> {
    let (uvs, vals) = eval_plane_grid(patch, origin, normal_unit);
    let mut segs = Vec::new();
    for iu in 0..MARCHING_GRID {
        for iv in 0..MARCHING_GRID {
            let corners = [
                (uvs[iu][iv], vals[iu][iv]),
                (uvs[iu + 1][iv], vals[iu + 1][iv]),
                (uvs[iu + 1][iv + 1], vals[iu + 1][iv + 1]),
                (uvs[iu][iv + 1], vals[iu][iv + 1]),
            ];
            push_cell_segments(&corners, &mut segs);
        }
    }
    segs
}

fn eval_plane_grid(
    patch: &NurbsSurfacePatch,
    origin: [f64; 3],
    normal_unit: [f64; 3],
) -> (Vec<Vec<[f64; 2]>>, Vec<Vec<f64>>) {
    let ((u_min, u_max), (v_min, v_max)) = (patch.u_domain(), patch.v_domain());
    let g = MARCHING_GRID;
    let mut vals = vec![vec![0.0; g + 1]; g + 1];
    let mut uvs = vec![vec![[0.0; 2]; g + 1]; g + 1];
    for iu in 0..=g {
        let u = u_min + (iu as f64 / g as f64) * (u_max - u_min);
        for iv in 0..=g {
            let v = v_min + (iv as f64 / g as f64) * (v_max - v_min);
            uvs[iu][iv] = [u, v];
            vals[iu][iv] = signed_plane_dist(patch.eval(u, v), origin, normal_unit);
        }
    }
    (uvs, vals)
}

fn push_cell_segments(corners: &[([f64; 2], f64); 4], segs: &mut Vec<([f64; 2], [f64; 2])>) {
    let mut hits = Vec::with_capacity(4);
    for e in 0..4 {
        let ((p0, f0), (p1, f1)) = (corners[e], corners[(e + 1) % 4]);
        if (f0 <= 0.0) != (f1 <= 0.0) {
            let d = f1 - f0;
            let t = if d.abs() > crate::tolerances::MACHINE_GUARD_TOL {
                -f0 / d
            } else {
                0.5
            };
            hits.push([p0[0] + t * (p1[0] - p0[0]), p0[1] + t * (p1[1] - p0[1])]);
        }
    }
    if hits.len() == 2 && hypot2(hits[0], hits[1]) > crate::tolerances::SINGULARITY_TOL {
        segs.push((hits[0], hits[1]));
    } else if hits.len() == 4 {
        segs.extend([(hits[0], hits[1]), (hits[2], hits[3])]);
    }
}

fn stitch_longest_chain(segs: &[([f64; 2], [f64; 2])]) -> Vec<[f64; 2]> {
    let mut used = vec![false; segs.len()];
    let mut best: Vec<[f64; 2]> = Vec::new();
    for start in 0..segs.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut chain = vec![segs[start].0, segs[start].1];
        while extend_chain(segs, &mut used, &mut chain) {}
        if chain.len() > best.len() {
            best = chain;
        }
    }
    best
}

fn extend_chain(
    segs: &[([f64; 2], [f64; 2])],
    used: &mut [bool],
    chain: &mut Vec<[f64; 2]>,
) -> bool {
    let mut extended = false;
    for (i, &seg) in segs.iter().enumerate() {
        if !used[i] && try_attach_segment(chain, seg) {
            used[i] = true;
            extended = true;
        }
    }
    extended
}

fn try_attach_segment(chain: &mut Vec<[f64; 2]>, (a, b): ([f64; 2], [f64; 2])) -> bool {
    let tol = crate::tolerances::COARSE_SOLVER_TOL;
    let last = *chain.last().unwrap_or(&a);
    if hypot2(last, a) < tol {
        chain.push(b);
    } else if hypot2(last, b) < tol {
        chain.push(a);
    } else if hypot2(chain[0], b) < tol {
        chain.insert(0, a);
    } else if hypot2(chain[0], a) < tol {
        chain.insert(0, b);
    } else {
        return false;
    }
    true
}

fn refine_plane_uv(
    patch: &NurbsSurfacePatch,
    origin: [f64; 3],
    normal_unit: [f64; 3],
    mut uv: [f64; 2],
) -> [f64; 2] {
    let ((u_min, u_max), (v_min, v_max)) = (patch.u_domain(), patch.v_domain());
    let tol = crate::tolerances::DIRECTION_TOL;
    let pin = (
        (uv[0] - u_min).abs() < tol || (uv[0] - u_max).abs() < tol,
        (uv[1] - v_min).abs() < tol || (uv[1] - v_max).abs() < tol,
    );
    for _ in 0..20 {
        let Some(next) = plane_newton_step(patch, origin, normal_unit, uv, pin) else {
            break;
        };
        uv = [next[0].clamp(u_min, u_max), next[1].clamp(v_min, v_max)];
    }
    uv
}

fn plane_newton_step(
    patch: &NurbsSurfacePatch,
    origin: [f64; 3],
    n: [f64; 3],
    uv: [f64; 2],
    (pin_u, pin_v): (bool, bool),
) -> Option<[f64; 2]> {
    let f = signed_plane_dist(patch.eval(uv[0], uv[1]), origin, n);
    if f.abs() < NEWTON_TOL {
        return None;
    }
    let grad = |pin, d| if pin { 0.0 } else { vec3::dot(d, n) };
    let (fu, fv) = (
        grad(pin_u, patch.du(uv[0], uv[1])),
        grad(pin_v, patch.dv(uv[0], uv[1])),
    );
    let g2 = fu * fu + fv * fv;
    (g2 >= crate::tolerances::SQUARED_LENGTH_TOL)
        .then_some([uv[0] - f * fu / g2, uv[1] - f * fv / g2])
}

fn resample_and_refine_plane_uv(
    patch: &NurbsSurfacePatch,
    origin: [f64; 3],
    n: [f64; 3],
    pts: &[[f64; 2]],
    count: usize,
) -> Vec<[f64; 2]> {
    let cum = cumulative_uv_lengths(pts);
    let total = *cum.last().unwrap_or(&0.0);
    if total <= crate::tolerances::SINGULARITY_TOL || count < 2 {
        return pts.to_vec();
    }
    let mut seg = 0usize;
    (0..count)
        .map(|i| {
            let uv = interp_uv_at_arc(pts, &cum, total * (i as f64 / (count - 1) as f64), &mut seg);
            refine_plane_uv(patch, origin, n, uv)
        })
        .collect()
}

fn cumulative_uv_lengths(pts: &[[f64; 2]]) -> Vec<f64> {
    let mut cum = vec![0.0; pts.len()];
    for i in 1..pts.len() {
        cum[i] = cum[i - 1] + hypot2(pts[i], pts[i - 1]);
    }
    cum
}

fn interp_uv_at_arc(pts: &[[f64; 2]], cum: &[f64], s: f64, seg: &mut usize) -> [f64; 2] {
    while *seg + 1 < pts.len() - 1 && cum[*seg + 1] < s {
        *seg += 1;
    }
    let seg_len = (cum[*seg + 1] - cum[*seg]).max(crate::tolerances::MACHINE_GUARD_TOL);
    let alpha = ((s - cum[*seg]) / seg_len).clamp(0.0, 1.0);
    [
        pts[*seg][0] + alpha * (pts[*seg + 1][0] - pts[*seg][0]),
        pts[*seg][1] + alpha * (pts[*seg + 1][1] - pts[*seg][1]),
    ]
}
