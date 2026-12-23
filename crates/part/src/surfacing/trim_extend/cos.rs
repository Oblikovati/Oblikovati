// SPDX-License-Identifier: GPL-2.0-only
//! Curve-on-Surface (COS) projection (normal & directional ray-surface) on NURBS patches
//! (Milestone M49 P2, #4253).

pub use super::cos_intersect::surface_plane_intersection_cos;

use super::{TrimExtendError, cos_fit::fit_projection, solve_dense_system};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BsplineCurve2dModel, BsplinePoint2,
};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch,
    basis::{basis_functions, find_span},
};
use crate::vec3;
use serde::{Deserialize, Serialize};

pub(crate) const RESIDUAL_LIMIT: f64 = 1e-5;
const NEWTON_TOL: f64 = 1e-11;
// tol:geometric — the part along the surface (cm) of the line from a foot to its point.
const FOOT_TOL: f64 = 1e-8;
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
    let direction = direction.map(unit_direction).transpose()?;
    fit_projection(&CurveProjection {
        curve,
        patch,
        direction,
    })
}

fn unit_direction(direction: [f64; 3]) -> Result<[f64; 3], TrimExtendError> {
    if direction.iter().any(|c| !c.is_finite()) {
        return Err(TrimExtendError::InvalidInput(format!(
            "projection direction {direction:?}: expected finite coordinates"
        )));
    }
    vec3::normalize(direction, crate::tolerances::SINGULARITY_TOL).ok_or_else(|| {
        TrimExtendError::InvalidInput(format!(
            "projection direction {direction:?}: must be non-zero"
        ))
    })
}

/// One curve, one surface, and the rule that connects their points.
pub(super) struct CurveProjection<'a> {
    pub(super) curve: &'a NurbsCurve3D,
    patch: &'a NurbsSurfacePatch,
    direction: Option<[f64; 3]>,
}

impl CurveProjection<'_> {
    /// The curve point at the fraction `alpha` of the parameter range.
    fn source_point(&self, alpha: f64) -> [f64; 3] {
        let (t0, t1) = self.curve.domain();
        self.curve.eval(t0 + alpha * (t1 - t0))
    }

    pub(super) fn foot(
        &self,
        alpha: f64,
        seed: Option<[f64; 2]>,
    ) -> Result<[f64; 2], TrimExtendError> {
        let q = self.source_point(alpha);
        match self.direction {
            None => Ok(closest_point_on_patch(self.patch, q, seed)),
            Some(direction) => ray_intersect_patch(self.patch, q, direction, seed),
        }
    }

    /// The 3D distance between `cos` and the exact projection at `alpha`.
    pub(super) fn residual(
        &self,
        cos: &CurveOnSurface2D,
        alpha: f64,
    ) -> Result<f64, TrimExtendError> {
        let uv = cos.eval(alpha);
        let point = self.patch.eval(uv[0], uv[1]);
        if let Some(direction) = self.direction {
            return Ok(ray_perp_dist(point, self.source_point(alpha), direction));
        }
        let exact = self.foot(alpha, Some(uv))?;
        let exact = self.patch.eval(exact[0], exact[1]);
        Ok(vec3::norm(vec3::sub(point, exact)))
    }
}

/// A curve is continuous, thus the foot of the sample beside `q` leads to the foot of `q`. The scan
/// of the full patch runs only without such a seed, or when the seed does not lead to a foot.
fn closest_point_on_patch(
    patch: &NurbsSurfacePatch,
    q: [f64; 3],
    seed: Option<[f64; 2]>,
) -> [f64; 2] {
    if let Some(seed) = seed {
        let near = descend_to_foot(patch, q, seed);
        if is_foot(patch, q, near) {
            return near;
        }
    }
    descend_to_foot(patch, q, coarse_closest_uv(patch, q, seed))
}

/// At a foot, the line to `q` has no part along the surface that a move in the patch can remove.
fn is_foot(patch: &NurbsSurfacePatch, q: [f64; 3], uv: [f64; 2]) -> bool {
    let (point, su, sv) = patch.eval_with_partials(uv[0], uv[1]);
    let r = vec3::sub(point, q);
    let settled = |tangent: [f64; 3], at: f64, (low, high): (f64, f64)| {
        let slope = vec3::dot(tangent, r);
        slope.abs() <= FOOT_TOL * vec3::norm(tangent)
            || (at <= low && slope > 0.0)
            || (at >= high && slope < 0.0)
    };
    settled(su, uv[0], patch.u_domain()) && settled(sv, uv[1], patch.v_domain())
}

/// Damped Gauss-Newton steps that never increase the distance to `q`.
fn descend_to_foot(patch: &NurbsSurfacePatch, q: [f64; 3], start: [f64; 2]) -> [f64; 2] {
    let mut best = start;
    for _ in 0..MAX_NEWTON_ITERS {
        let Some(step) = newton_step(patch, q, best) else {
            break;
        };
        let Some(next) = shorter_distance(patch, q, best, step) else {
            break;
        };
        let moved = (next[0] - best[0]).abs().max((next[1] - best[1]).abs());
        best = next;
        if moved < NEWTON_TOL {
            break;
        }
    }
    best
}

/// `None` when the slope of the distance is zero, or when the surface is singular here.
fn newton_step(patch: &NurbsSurfacePatch, q: [f64; 3], at: [f64; 2]) -> Option<[f64; 2]> {
    let (point, su, sv) = patch.eval_with_partials(at[0], at[1]);
    let r = vec3::sub(point, q);
    let (g0, g1) = (vec3::dot(su, r), vec3::dot(sv, r));
    if g0.abs().max(g1.abs()) < NEWTON_TOL {
        return None;
    }
    let a00 = vec3::dot(su, su) + crate::tolerances::SINGULARITY_TOL;
    let a01 = vec3::dot(su, sv);
    let a11 = vec3::dot(sv, sv) + crate::tolerances::SINGULARITY_TOL;
    let det = a00 * a11 - a01 * a01;
    (det.abs() >= crate::tolerances::SQUARED_LENGTH_TOL)
        .then(|| [-(a11 * g0 - a01 * g1) / det, -(-a01 * g0 + a00 * g1) / det])
}

fn shorter_distance(
    patch: &NurbsSurfacePatch,
    q: [f64; 3],
    at: [f64; 2],
    step: [f64; 2],
) -> Option<[f64; 2]> {
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let distance_sq = |uv: [f64; 2]| vec3::norm_sq(vec3::sub(patch.eval(uv[0], uv[1]), q));
    let limit = distance_sq(at) + crate::tolerances::MACHINE_GUARD_TOL;
    let halvings = std::iter::successors(Some(1.0_f64), |part| Some(part * 0.5));
    halvings
        .take_while(|part| *part >= 1e-4)
        .map(|part| {
            [
                (at[0] + part * step[0]).clamp(u_min, u_max),
                (at[1] + part * step[1]).clamp(v_min, v_max),
            ]
        })
        .find(|next| distance_sq(*next) <= limit)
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

pub(crate) fn hypot2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
