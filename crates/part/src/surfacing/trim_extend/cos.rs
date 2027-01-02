// SPDX-License-Identifier: GPL-2.0-only
//! Curve-on-Surface (COS) projection (normal & directional ray-surface) on NURBS patches
//! (Milestone M49 P2, #4253).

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
    fit_projection(&CurveProjection::new(curve, patch, direction)?)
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

impl<'a> CurveProjection<'a> {
    pub(super) fn new(
        curve: &'a NurbsCurve3D,
        patch: &'a NurbsSurfacePatch,
        direction: Option<[f64; 3]>,
    ) -> Result<Self, TrimExtendError> {
        let direction = direction.map(unit_direction).transpose()?;
        Ok(Self {
            curve,
            patch,
            direction,
        })
    }

    /// The foot at the fraction `alpha`, and its distance from the curve.
    pub(super) fn reach(
        &self,
        alpha: f64,
        seed: Option<[f64; 2]>,
    ) -> Result<([f64; 2], f64), TrimExtendError> {
        let foot = self.foot(alpha, seed)?;
        let point = self.patch.eval(foot[0], foot[1]);
        Ok((foot, vec3::dist(point, self.source_point(alpha))))
    }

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
pub(crate) fn closest_point_on_patch(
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
        .then_some([-(a11 * g0 - a01 * g1) / det, -(-a01 * g0 + a00 * g1) / det])
}

fn shorter_distance(
    patch: &NurbsSurfacePatch,
    q: [f64; 3],
    at: [f64; 2],
    step: [f64; 2],
) -> Option<[f64; 2]> {
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    let dist_sq = |uv: [f64; 2]| vec3::norm_sq(vec3::sub(patch.eval(uv[0], uv[1]), q));
    let limit = dist_sq(at) + crate::tolerances::MACHINE_GUARD_TOL;
    let step_uv = |p: f64| {
        [
            (at[0] + p * step[0]).clamp(u0, u1),
            (at[1] + p * step[1]).clamp(v0, v1),
        ]
    };
    std::iter::successors(Some(1.0_f64), |part| Some(part * 0.5))
        .take_while(|part| *part >= 1e-4)
        .map(step_uv)
        .find(|next| dist_sq(*next) <= limit)
}

fn coarse_closest_uv(patch: &NurbsSurfacePatch, q: [f64; 3], seed: Option<[f64; 2]>) -> [f64; 2] {
    let ((u_min, u_max), (v_min, v_max)) = (patch.u_domain(), patch.v_domain());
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
                (best_sq, best) = (d2, [u, v]);
            }
        }
    }
    best
}

/// A line can meet a closed surface two times. The foot of the sample beside `q` keeps the curve on
/// one side. Without such a foot, the hit nearest to `q` is the correct one.
fn ray_intersect_patch(
    patch: &NurbsSurfacePatch,
    q: [f64; 3],
    dir: [f64; 3],
    seed: Option<[f64; 2]>,
) -> Result<[f64; 2], TrimExtendError> {
    if let Some(seed) = seed
        && let Ok(near) = descend_to_ray(patch, (q, dir), seed)
        && ray_perp_dist(patch.eval(near[0], near[1]), q, dir) <= RESIDUAL_LIMIT
    {
        return Ok(near);
    }
    nearest_ray_hit(patch, q, dir)
}

/// The two sides of a closed surface can have equal distances from the line. A choice by that
/// distance is then a choice by rounding, which is different on each platform.
fn nearest_ray_hit(
    patch: &NurbsSurfacePatch,
    q: [f64; 3],
    dir: [f64; 3],
) -> Result<[f64; 2], TrimExtendError> {
    let (mut least_miss, mut nearest) = (f64::INFINITY, None);
    for start in ray_starts(patch, q, dir) {
        if let Ok(hit) = descend_to_ray(patch, (q, dir), start) {
            let pt = patch.eval(hit[0], hit[1]);
            record_ray_hit(pt, (q, dir), hit, &mut least_miss, &mut nearest);
        }
    }
    nearest
        .map(|(hit, _)| hit)
        .ok_or_else(|| missed_ray_err(least_miss))
}

fn missed_ray_err(least_miss: f64) -> TrimExtendError {
    TrimExtendError::SolverDidNotConverge(format!(
        "ray-surface projection missed patch (perp distance {least_miss:.3e})"
    ))
}

fn record_ray_hit(
    point: [f64; 3],
    (q, dir): ([f64; 3], [f64; 3]),
    hit: [f64; 2],
    least_miss: &mut f64,
    nearest: &mut Option<([f64; 2], f64)>,
) {
    let miss = ray_perp_dist(point, q, dir);
    *least_miss = least_miss.min(miss);
    let along = vec3::dot(vec3::sub(point, q), dir);
    if miss <= RESIDUAL_LIMIT && nearest.is_none_or(|(_, best)| is_nearer(along, best)) {
        *nearest = Some((hit, along));
    }
}

/// Of two hits at the same distance before and behind `q`, the one in the direction is nearer.
fn is_nearer(along: f64, best: f64) -> bool {
    let shorter = best.abs() - along.abs();
    shorter > RESIDUAL_LIMIT || (shorter.abs() <= RESIDUAL_LIMIT && along > 0.0 && best < 0.0)
}

/// Damped Newton steps to the point where the line through `q` meets the patch.
fn descend_to_ray(
    patch: &NurbsSurfacePatch,
    (q, dir): ([f64; 3], [f64; 3]),
    start: [f64; 2],
) -> Result<[f64; 2], TrimExtendError> {
    let mut best = start;
    let mut s = vec3::dot(vec3::sub(patch.eval(best[0], best[1]), q), dir);
    for _ in 0..MAX_NEWTON_ITERS {
        let f = ray_gap(patch, q, dir, (best, s));
        if vec3::norm(f) < NEWTON_TOL {
            break;
        }
        let step = ray_step(patch, dir, best, f)?;
        let Some(next) = shorter_gap(patch, (q, dir), (best, s), step) else {
            break;
        };
        (best, s) = next;
    }
    Ok(best)
}

/// The vector from the point `s` on the line to the point `uv` on the patch.
fn ray_gap(
    patch: &NurbsSurfacePatch,
    q: [f64; 3],
    dir: [f64; 3],
    (uv, s): ([f64; 2], f64),
) -> [f64; 3] {
    vec3::sub(vec3::sub(patch.eval(uv[0], uv[1]), q), vec3::scale(dir, s))
}

fn ray_step(
    patch: &NurbsSurfacePatch,
    dir: [f64; 3],
    at: [f64; 2],
    gap: [f64; 3],
) -> Result<[f64; 3], TrimExtendError> {
    let (su, sv) = (patch.du(at[0], at[1]), patch.dv(at[0], at[1]));
    let matrix = (0..3).map(|i| vec![su[i], sv[i], -dir[i]]).collect();
    let right = gap.iter().map(|part| vec![-part]).collect();
    let delta = solve_dense_system(matrix, right)?;
    Ok([delta[0][0], delta[1][0], delta[2][0]])
}

fn shorter_gap(
    patch: &NurbsSurfacePatch,
    (q, dir): ([f64; 3], [f64; 3]),
    (at, s): ([f64; 2], f64),
    step: [f64; 3],
) -> Option<([f64; 2], f64)> {
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let limit = vec3::norm(ray_gap(patch, q, dir, (at, s)));
    std::iter::successors(Some(1.0_f64), |part| Some(part * 0.5))
        .take_while(|part| *part >= 1e-4)
        .map(|part| {
            let u = (at[0] + part * step[0]).clamp(u_min, u_max);
            let v = (at[1] + part * step[1]).clamp(v_min, v_max);
            ([u, v], s + part * step[2])
        })
        .find(|next| vec3::norm(ray_gap(patch, q, dir, *next)) < limit)
}

/// The points of a coarse grid that are nearer to the line than the points beside them: each side
/// of the surface that the line meets has one.
fn ray_starts(patch: &NurbsSurfacePatch, q: [f64; 3], dir: [f64; 3]) -> Vec<[f64; 2]> {
    let uv = |iu, iv| coarse_grid_uv(patch, iu, iv);
    let misses: Vec<Vec<f64>> = (0..=COARSE_GRID)
        .map(|iu| {
            (0..=COARSE_GRID)
                .map(|iv| {
                    let [u, v] = uv(iu, iv);
                    ray_perp_dist(patch.eval(u, v), q, dir)
                })
                .collect()
        })
        .collect();
    let steps = (0..=COARSE_GRID).flat_map(|iu| (0..=COARSE_GRID).map(move |iv| (iu, iv)));
    steps
        .filter(|&(iu, iv)| is_local_min_miss(&misses, iu, iv))
        .map(|(iu, iv)| uv(iu, iv))
        .collect()
}

fn coarse_grid_uv(patch: &NurbsSurfacePatch, iu: usize, iv: usize) -> [f64; 2] {
    let at = |(low, high): (f64, f64), step: usize| {
        low + (step as f64 / COARSE_GRID as f64) * (high - low)
    };
    [at(patch.u_domain(), iu), at(patch.v_domain(), iv)]
}

fn is_local_min_miss(misses: &[Vec<f64>], iu: usize, iv: usize) -> bool {
    let beside = |step: usize| step.saturating_sub(1)..=(step + 1).min(COARSE_GRID);
    beside(iu)
        .flat_map(|ju| beside(iv).map(move |jv| (ju, jv)))
        .all(|(ju, jv)| misses[iu][iv] <= misses[ju][jv])
}

fn ray_perp_dist(p: [f64; 3], q: [f64; 3], dir_unit: [f64; 3]) -> f64 {
    let diff = vec3::sub(p, q);
    let along = vec3::dot(diff, dir_unit);
    vec3::norm(vec3::sub(diff, vec3::scale(dir_unit, along)))
}

pub(crate) fn hypot2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
