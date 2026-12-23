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
    if plane_origin.iter().any(|c| !c.is_finite()) || plane_normal.iter().any(|c| !c.is_finite()) {
        return Err(TrimExtendError::InvalidInput(
            "plane origin and normal must have finite coordinates".into(),
        ));
    }
    let n_unit =
        vec3::normalize(plane_normal, crate::tolerances::SINGULARITY_TOL).ok_or_else(|| {
            TrimExtendError::InvalidInput(format!(
                "plane normal {plane_normal:?}: must be non-zero"
            ))
        })?;

    let segments = marching_squares_segments(patch, plane_origin, n_unit);
    if segments.is_empty() {
        return Err(TrimExtendError::NoIntersection(
            "plane does not intersect the NURBS surface patch".into(),
        ));
    }
    let chain = stitch_longest_chain(&segments);
    let mut refined = Vec::with_capacity(chain.len());
    for &uv in &chain {
        let r = refine_plane_uv(patch, plane_origin, n_unit, uv);
        if refined
            .last()
            .is_none_or(|prev: &[f64; 2]| hypot2(r, *prev) > crate::tolerances::FINE_NUMERIC_TOL)
        {
            refined.push(r);
        }
    }
    if refined.len() < 2 {
        return Err(TrimExtendError::NoIntersection(
            "plane intersection collapsed to a single point".into(),
        ));
    }
    let resampled = resample_and_refine_plane_uv(patch, plane_origin, n_unit, &refined, 65);
    let mut cos = fit_uv_bspline(&resampled)?;
    let mut max_err = 0.0f64;
    let (t0, t1) = cos.domain();
    let checks = (resampled.len() * 4).max(40);
    for i in 0..=checks {
        let t = t0 + (i as f64 / checks as f64) * (t1 - t0);
        let [u, v] = cos.eval(t);
        let err = signed_plane_dist(patch.eval(u, v), plane_origin, n_unit).abs();
        max_err = max_err.max(err);
    }
    cos.max_3d_residual = max_err;
    if max_err >= RESIDUAL_LIMIT {
        return Err(TrimExtendError::SolverDidNotConverge(format!(
            "plane intersection residual {max_err:.3e} exceeded limit {RESIDUAL_LIMIT:.1e}"
        )));
    }
    Ok(cos)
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
    let (t0, t1) = cos.domain();
    let count = samples.max(4);
    let mut pts: Vec<[f64; 3]> = Vec::with_capacity(count);
    for i in 0..count {
        let t = t0 + (i as f64 / (count - 1) as f64) * (t1 - t0);
        let [u, v] = cos.eval(t);
        let p = patch.eval(u, v);
        if pts
            .last()
            .is_none_or(|prev| vec3::dist(p, *prev) > crate::tolerances::FINE_NUMERIC_TOL)
        {
            pts.push(p);
        }
    }
    if pts.len() < 2 {
        return Err(TrimExtendError::NoIntersection(
            "plane section curve collapsed to a single 3D point".into(),
        ));
    }
    let eff_degree = degree.clamp(1, (pts.len() - 1).min(7));
    NurbsCurve3D::interpolate_edit_points(eff_degree, &pts).map_err(TrimExtendError::GeometryError)
}

fn signed_plane_dist(p: [f64; 3], origin: [f64; 3], normal_unit: [f64; 3]) -> f64 {
    vec3::dot(vec3::sub(p, origin), normal_unit)
}

fn marching_squares_segments(
    patch: &NurbsSurfacePatch,
    origin: [f64; 3],
    normal_unit: [f64; 3],
) -> Vec<([f64; 2], [f64; 2])> {
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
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
    let mut segs = Vec::new();
    for iu in 0..g {
        for iv in 0..g {
            let corners = [
                (uvs[iu][iv], vals[iu][iv]),
                (uvs[iu + 1][iv], vals[iu + 1][iv]),
                (uvs[iu + 1][iv + 1], vals[iu + 1][iv + 1]),
                (uvs[iu][iv + 1], vals[iu][iv + 1]),
            ];
            let mut hits = Vec::with_capacity(4);
            for e in 0..4 {
                let (p0, f0) = corners[e];
                let (p1, f1) = corners[(e + 1) % 4];
                if (f0 <= 0.0) != (f1 <= 0.0) {
                    let denom = f1 - f0;
                    let t = if denom.abs() > crate::tolerances::MACHINE_GUARD_TOL {
                        -f0 / denom
                    } else {
                        0.5
                    };
                    hits.push([p0[0] + t * (p1[0] - p0[0]), p0[1] + t * (p1[1] - p0[1])]);
                }
            }
            if hits.len() == 2 && hypot2(hits[0], hits[1]) > crate::tolerances::SINGULARITY_TOL {
                segs.push((hits[0], hits[1]));
            } else if hits.len() == 4 {
                segs.push((hits[0], hits[1]));
                segs.push((hits[2], hits[3]));
            }
        }
    }
    segs
}

fn stitch_longest_chain(segs: &[([f64; 2], [f64; 2])]) -> Vec<[f64; 2]> {
    let mut used = vec![false; segs.len()];
    let mut best: Vec<[f64; 2]> = Vec::new();
    let tol = crate::tolerances::COARSE_SOLVER_TOL;
    for start in 0..segs.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut chain = vec![segs[start].0, segs[start].1];
        loop {
            let mut extended = false;
            for i in 0..segs.len() {
                if used[i] {
                    continue;
                }
                let (a, b) = segs[i];
                if hypot2(*chain.last().unwrap_or(&a), a) < tol {
                    chain.push(b);
                    used[i] = true;
                    extended = true;
                } else if hypot2(*chain.last().unwrap_or(&b), b) < tol {
                    chain.push(a);
                    used[i] = true;
                    extended = true;
                } else if hypot2(chain[0], b) < tol {
                    chain.insert(0, a);
                    used[i] = true;
                    extended = true;
                } else if hypot2(chain[0], a) < tol {
                    chain.insert(0, b);
                    used[i] = true;
                    extended = true;
                }
            }
            if !extended {
                break;
            }
        }
        if chain.len() > best.len() {
            best = chain;
        }
    }
    best
}

fn refine_plane_uv(
    patch: &NurbsSurfacePatch,
    origin: [f64; 3],
    normal_unit: [f64; 3],
    mut uv: [f64; 2],
) -> [f64; 2] {
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let pin_u = (uv[0] - u_min).abs() < crate::tolerances::DIRECTION_TOL
        || (uv[0] - u_max).abs() < crate::tolerances::DIRECTION_TOL;
    let pin_v = (uv[1] - v_min).abs() < crate::tolerances::DIRECTION_TOL
        || (uv[1] - v_max).abs() < crate::tolerances::DIRECTION_TOL;
    for _ in 0..20 {
        let f = signed_plane_dist(patch.eval(uv[0], uv[1]), origin, normal_unit);
        if f.abs() < NEWTON_TOL {
            break;
        }
        let fu = if pin_u {
            0.0
        } else {
            vec3::dot(patch.du(uv[0], uv[1]), normal_unit)
        };
        let fv = if pin_v {
            0.0
        } else {
            vec3::dot(patch.dv(uv[0], uv[1]), normal_unit)
        };
        let g2 = fu * fu + fv * fv;
        if g2 < crate::tolerances::SQUARED_LENGTH_TOL {
            break;
        }
        uv[0] = (uv[0] - f * fu / g2).clamp(u_min, u_max);
        uv[1] = (uv[1] - f * fv / g2).clamp(v_min, v_max);
    }
    uv
}

fn resample_and_refine_plane_uv(
    patch: &NurbsSurfacePatch,
    origin: [f64; 3],
    normal_unit: [f64; 3],
    pts: &[[f64; 2]],
    target_count: usize,
) -> Vec<[f64; 2]> {
    let mut cum = vec![0.0; pts.len()];
    for i in 1..pts.len() {
        cum[i] = cum[i - 1] + hypot2(pts[i], pts[i - 1]);
    }
    let total = *cum.last().unwrap_or(&0.0);
    if total <= crate::tolerances::SINGULARITY_TOL || target_count < 2 {
        return pts.to_vec();
    }
    let mut out = Vec::with_capacity(target_count);
    let mut seg = 0usize;
    for i in 0..target_count {
        let s = total * (i as f64 / (target_count - 1) as f64);
        while seg + 1 < pts.len() - 1 && cum[seg + 1] < s {
            seg += 1;
        }
        let seg_len = (cum[seg + 1] - cum[seg]).max(crate::tolerances::MACHINE_GUARD_TOL);
        let alpha = ((s - cum[seg]) / seg_len).clamp(0.0, 1.0);
        let interp = [
            pts[seg][0] + alpha * (pts[seg + 1][0] - pts[seg][0]),
            pts[seg][1] + alpha * (pts[seg + 1][1] - pts[seg][1]),
        ];
        out.push(refine_plane_uv(patch, origin, normal_unit, interp));
    }
    out
}
