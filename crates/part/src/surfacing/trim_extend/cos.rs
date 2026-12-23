// SPDX-License-Identifier: GPL-2.0-only
//! Curve-on-Surface (COS) projection (normal & directional ray-surface) on NURBS patches
//! (Milestone M49 P2, #4253).

pub use super::cos_intersect::surface_plane_intersection_cos;

use super::{TrimExtendError, solve_dense_system};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BsplineCurve2dModel, BsplinePoint2,
};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch,
    basis::{averaged_clamped_knots, basis_functions, find_span},
};
use crate::vec3;
use serde::{Deserialize, Serialize};

pub(crate) const RESIDUAL_LIMIT: f64 = 1e-5;
const NEWTON_TOL: f64 = 1e-11;
const MAX_NEWTON_ITERS: usize = 40;
const COARSE_GRID: usize = 16;

/// 2D parametric UV B-spline curve lying on a NURBS surface patch (ADR-0044 COS / pcurve).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurveOnSurface2D {
    pub degree: usize,
    pub control_points: Vec<[f64; 2]>,
    pub knots: Vec<f64>,
    /// Verified worst-case 3D residual error (in database units `cm`) along the curve.
    pub max_3d_residual: f64,
}

impl CurveOnSurface2D {
    /// Active parameter domain `(t_min, t_max)`.
    /// Example: `let (t0, t1) = cos.domain();`
    pub fn domain(&self) -> (f64, f64) {
        (
            self.knots[self.degree],
            self.knots[self.control_points.len()],
        )
    }

    /// Evaluate the 2D UV coordinate `(u, v)` at parameter `t` via Cox-de Boor.
    /// Example: `let [u, v] = cos.eval(0.5);`
    pub fn eval(&self, t: f64) -> [f64; 2] {
        let n = self.control_points.len();
        let (t0, t1) = self.domain();
        let tc = t.clamp(t0, t1);
        let span = find_span(n, self.degree, tc, &self.knots);
        let basis = basis_functions(span, tc, self.degree, &self.knots);
        let mut uv = [0.0; 2];
        for (j, &b) in basis.iter().enumerate() {
            let cp = self.control_points[span - self.degree + j];
            uv[0] += b * cp[0];
            uv[1] += b * cp[1];
        }
        uv
    }

    /// Convert to an ADR-0044 `BsplineCurve2dModel` for `curves_on_surface` or loop `pcurve`.
    /// Example: `let pcurve = cos.to_bspline_curve2d_model();`
    pub fn to_bspline_curve2d_model(&self) -> BsplineCurve2dModel {
        BsplineCurve2dModel {
            degree: self.degree as i32,
            poles: self
                .control_points
                .iter()
                .map(|p| BsplinePoint2 { x: p[0], y: p[1] })
                .collect(),
            weights: None,
            knots: self.knots.clone(),
            periodic: false,
        }
    }

    /// Attach this curve-on-surface to an ADR-0044 `BrepFaceModel::curves_on_surface`.
    /// Example: `cos.attach_to_face(&mut body.faces[0]);`
    pub fn attach_to_face(&self, face: &mut BrepFaceModel) {
        face.curves_on_surface.push(self.to_bspline_curve2d_model());
    }

    /// Build a `BrepBodyModel` for `patch` with this curve attached in `faces[0].curves_on_surface`.
    /// Example: `let body = cos.to_brep_body_with_patch(&patch);`
    pub fn to_brep_body_with_patch(&self, patch: &NurbsSurfacePatch) -> BrepBodyModel {
        let mut body = patch.to_brep_body_model();
        if let Some(face) = body.faces.first_mut() {
            self.attach_to_face(face);
        }
        body
    }
}

/// Project a 3D NURBS curve onto `patch` along surface normals (`direction == None`) or along a
/// fixed 3D ray direction (`direction == Some(vec)`), returning a verified `CurveOnSurface2D`
/// with 3D residual `< 1e-5`.
///
/// Example:
/// ```ignore
/// let cos = project_curve_onto_surface(&curve, &patch, None)?;
/// assert!(cos.max_3d_residual < 1e-5);
/// ```ignore
pub fn project_curve_onto_surface(
    curve: &NurbsCurve3D,
    patch: &NurbsSurfacePatch,
    direction: Option<[f64; 3]>,
) -> Result<CurveOnSurface2D, TrimExtendError> {
    let dir_unit = match direction {
        Some(d) => {
            if d.iter().any(|c| !c.is_finite()) {
                return Err(TrimExtendError::InvalidInput(format!(
                    "projection direction {d:?}: expected finite coordinates"
                )));
            }
            let u = vec3::normalize(d, crate::tolerances::SINGULARITY_TOL).ok_or_else(|| {
                TrimExtendError::InvalidInput(format!(
                    "projection direction {d:?}: must be non-zero"
                ))
            })?;
            Some(u)
        }
        None => None,
    };

    let (t0, t1) = curve.domain();
    let mut sample_count = (curve.control_points.len() * 4).clamp(17, 65);
    let mut best_cos: Option<CurveOnSurface2D> = None;

    for _attempt in 0..4 {
        let mut uv_pts = Vec::with_capacity(sample_count);
        let mut prev_uv: Option<[f64; 2]> = None;
        for i in 0..sample_count {
            let alpha = (i as f64) / ((sample_count - 1) as f64);
            let t = t0 + alpha * (t1 - t0);
            let q = curve.eval(t);
            let uv = match dir_unit {
                None => closest_point_on_patch(patch, q, prev_uv)?,
                Some(d) => ray_intersect_patch(patch, q, d, prev_uv)?,
            };
            uv_pts.push(uv);
            prev_uv = Some(uv);
        }
        let params: Vec<f64> = (0..sample_count)
            .map(|i| (i as f64) / ((sample_count - 1) as f64))
            .collect();
        let mut cos = fit_uv_bspline_with_params(&uv_pts, &params)?;
        let residual = measure_projection_residual(curve, patch, &cos, dir_unit)?;
        cos.max_3d_residual = residual;
        if residual < RESIDUAL_LIMIT {
            return Ok(cos);
        }
        best_cos = Some(cos);
        sample_count = (sample_count * 2 - 1).min(257);
    }

    let residual = best_cos.map_or(f64::INFINITY, |c| c.max_3d_residual);
    Err(TrimExtendError::SolverDidNotConverge(format!(
        "COS projection 3D residual {residual:.3e} exceeded limit {RESIDUAL_LIMIT:.1e}"
    )))
}

fn closest_point_on_patch(
    patch: &NurbsSurfacePatch,
    q: [f64; 3],
    seed: Option<[f64; 2]>,
) -> Result<[f64; 2], TrimExtendError> {
    let mut best = coarse_closest_uv(patch, q, seed);
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    for _ in 0..MAX_NEWTON_ITERS {
        let r = vec3::sub(patch.eval(best[0], best[1]), q);
        let su = patch.du(best[0], best[1]);
        let sv = patch.dv(best[0], best[1]);
        let g0 = vec3::dot(su, r);
        let g1 = vec3::dot(sv, r);
        if g0.abs().max(g1.abs()) < NEWTON_TOL {
            break;
        }
        let a00 = vec3::dot(su, su) + crate::tolerances::SINGULARITY_TOL;
        let a01 = vec3::dot(su, sv);
        let a11 = vec3::dot(sv, sv) + crate::tolerances::SINGULARITY_TOL;
        let det = a00 * a11 - a01 * a01;
        if det.abs() < crate::tolerances::SQUARED_LENGTH_TOL {
            break;
        }
        let du = -(a11 * g0 - a01 * g1) / det;
        let dv = -(-a01 * g0 + a00 * g1) / det;
        let cur_sq = vec3::norm_sq(r);
        let mut step = 1.0;
        let mut accepted = false;
        while step >= 1e-4 {
            let nu = (best[0] + step * du).clamp(u_min, u_max);
            let nv = (best[1] + step * dv).clamp(v_min, v_max);
            let nr = vec3::sub(patch.eval(nu, nv), q);
            if vec3::norm_sq(nr) <= cur_sq + crate::tolerances::MACHINE_GUARD_TOL {
                let moved = (nu - best[0]).abs().max((nv - best[1]).abs());
                best = [nu, nv];
                accepted = true;
                if moved < NEWTON_TOL {
                    return Ok(best);
                }
                break;
            }
            step *= 0.5;
        }
        if !accepted {
            break;
        }
    }
    Ok(best)
}

fn coarse_closest_uv(patch: &NurbsSurfacePatch, q: [f64; 3], seed: Option<[f64; 2]>) -> [f64; 2] {
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let mut best = seed.unwrap_or([0.5 * (u_min + u_max), 0.5 * (v_min + v_max)]);
    let mut best_sq = vec3::norm_sq(vec3::sub(patch.eval(best[0], best[1]), q));
    if seed.is_some() && best_sq < 1e-4 {
        return best;
    }
    for iu in 0..=COARSE_GRID {
        let u = u_min + (iu as f64 / COARSE_GRID as f64) * (u_max - u_min);
        for iv in 0..=COARSE_GRID {
            let v = v_min + (iv as f64 / COARSE_GRID as f64) * (v_max - v_min);
            let d2 = vec3::norm_sq(vec3::sub(patch.eval(u, v), q));
            if d2 < best_sq {
                best_sq = d2;
                best = [u, v];
            }
        }
    }
    best
}

fn ray_intersect_patch(
    patch: &NurbsSurfacePatch,
    q: [f64; 3],
    dir: [f64; 3],
    seed: Option<[f64; 2]>,
) -> Result<[f64; 2], TrimExtendError> {
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let mut best = coarse_ray_uv(patch, q, dir, seed);
    let mut s = vec3::dot(vec3::sub(patch.eval(best[0], best[1]), q), dir);

    for _ in 0..MAX_NEWTON_ITERS {
        let p = patch.eval(best[0], best[1]);
        let f = vec3::sub(vec3::sub(p, q), vec3::scale(dir, s));
        let err = vec3::norm(f);
        if err < NEWTON_TOL {
            return Ok(best);
        }
        let su = patch.du(best[0], best[1]);
        let sv = patch.dv(best[0], best[1]);
        let mat = vec![
            vec![su[0], sv[0], -dir[0]],
            vec![su[1], sv[1], -dir[1]],
            vec![su[2], sv[2], -dir[2]],
        ];
        let rhs = vec![vec![-f[0]], vec![-f[1]], vec![-f[2]]];
        let delta = solve_dense_system(mat, rhs)?;
        let (du, dv, ds) = (delta[0][0], delta[1][0], delta[2][0]);
        let mut step = 1.0;
        let mut accepted = false;
        while step >= 1e-4 {
            let nu = (best[0] + step * du).clamp(u_min, u_max);
            let nv = (best[1] + step * dv).clamp(v_min, v_max);
            let ns = s + step * ds;
            let nf = vec3::sub(vec3::sub(patch.eval(nu, nv), q), vec3::scale(dir, ns));
            if vec3::norm(nf) < err {
                best = [nu, nv];
                s = ns;
                accepted = true;
                break;
            }
            step *= 0.5;
        }
        if !accepted {
            break;
        }
    }
    let perp = ray_perp_dist(patch.eval(best[0], best[1]), q, dir);
    if perp > RESIDUAL_LIMIT {
        return Err(TrimExtendError::SolverDidNotConverge(format!(
            "ray-surface projection missed patch (perp distance {perp:.3e})"
        )));
    }
    Ok(best)
}

fn coarse_ray_uv(
    patch: &NurbsSurfacePatch,
    q: [f64; 3],
    dir: [f64; 3],
    seed: Option<[f64; 2]>,
) -> [f64; 2] {
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let mut best = seed.unwrap_or([0.5 * (u_min + u_max), 0.5 * (v_min + v_max)]);
    let mut best_d = ray_perp_dist(patch.eval(best[0], best[1]), q, dir);
    if seed.is_some() && best_d < 1e-2 {
        return best;
    }
    for iu in 0..=COARSE_GRID {
        let u = u_min + (iu as f64 / COARSE_GRID as f64) * (u_max - u_min);
        for iv in 0..=COARSE_GRID {
            let v = v_min + (iv as f64 / COARSE_GRID as f64) * (v_max - v_min);
            let d = ray_perp_dist(patch.eval(u, v), q, dir);
            if d < best_d {
                best_d = d;
                best = [u, v];
            }
        }
    }
    best
}

fn ray_perp_dist(p: [f64; 3], q: [f64; 3], dir_unit: [f64; 3]) -> f64 {
    let diff = vec3::sub(p, q);
    let along = vec3::dot(diff, dir_unit);
    vec3::norm(vec3::sub(diff, vec3::scale(dir_unit, along)))
}

fn measure_projection_residual(
    curve: &NurbsCurve3D,
    patch: &NurbsSurfacePatch,
    cos: &CurveOnSurface2D,
    dir_unit: Option<[f64; 3]>,
) -> Result<f64, TrimExtendError> {
    let (c0, c1) = curve.domain();
    let (k0, k1) = cos.domain();
    let checks = (cos.control_points.len() * 3).max(32);
    let mut max_err = 0.0f64;
    for i in 0..=checks {
        let a = (i as f64) / (checks as f64);
        let tc = c0 + a * (c1 - c0);
        let tk = k0 + a * (k1 - k0);
        let uv = cos.eval(tk);
        let p_cos = patch.eval(uv[0], uv[1]);
        let q = curve.eval(tc);
        let err = match dir_unit {
            Some(d) => ray_perp_dist(p_cos, q, d),
            None => {
                let exact_uv = closest_point_on_patch(patch, q, Some(uv))?;
                let p_exact = patch.eval(exact_uv[0], exact_uv[1]);
                vec3::norm(vec3::sub(p_cos, p_exact))
            }
        };
        max_err = max_err.max(err);
    }
    Ok(max_err)
}

pub(crate) fn fit_uv_bspline(uv_pts: &[[f64; 2]]) -> Result<CurveOnSurface2D, TrimExtendError> {
    let params = centripetal_params_2d(uv_pts);
    fit_uv_bspline_with_params(uv_pts, &params)
}

fn fit_uv_bspline_with_params(
    uv_pts: &[[f64; 2]],
    params: &[f64],
) -> Result<CurveOnSurface2D, TrimExtendError> {
    let n = uv_pts.len();
    if n < 2 || params.len() != n {
        return Err(TrimExtendError::InvalidInput(format!(
            "need at least 2 UV points with matching params to fit COS, got {n}"
        )));
    }
    let degree = (n - 1).min(3);
    let knots = averaged_clamped_knots(params, degree);
    let mut mat = vec![vec![0.0; n]; n];
    for (row, &u) in params.iter().enumerate() {
        let span = find_span(n, degree, u, &knots);
        let basis = basis_functions(span, u, degree, &knots);
        for (j, &val) in basis.iter().enumerate() {
            mat[row][span - degree + j] = val;
        }
    }
    let rhs: Vec<Vec<f64>> = uv_pts.iter().map(|p| vec![p[0], p[1]]).collect();
    let sol = solve_dense_system(mat, rhs)?;
    let control_points = sol.into_iter().map(|r| [r[0], r[1]]).collect();
    Ok(CurveOnSurface2D {
        degree,
        control_points,
        knots,
        max_3d_residual: 0.0,
    })
}

fn centripetal_params_2d(pts: &[[f64; 2]]) -> Vec<f64> {
    let n = pts.len();
    let mut cum = vec![0.0; n];
    for i in 1..n {
        let d = hypot2(pts[i], pts[i - 1]).max(crate::tolerances::SINGULARITY_TOL);
        cum[i] = cum[i - 1] + d.sqrt();
    }
    let total = cum[n - 1];
    if total <= crate::tolerances::ULTRA_FINE_TOL {
        return (0..n).map(|i| i as f64 / (n - 1) as f64).collect();
    }
    cum.into_iter().map(|c| c / total).collect()
}

pub(crate) fn hypot2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
