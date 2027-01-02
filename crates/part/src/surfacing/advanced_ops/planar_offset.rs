// SPDX-License-Identifier: GPL-2.0-only
//! Advanced surfacing operations: Set Planar, Constant & Variable Surface Offset,
//! and Multi-Surface Draft (Milestone M49 Step 6B-1, #4251, #4252, #4261).

use super::super::{
    curves::NurbsCurve3D,
    primary_surfaces::{NurbsSurfacePatch, orthogonal_unit, primitive_plane},
    trim_extend::trim_surface_to_regions,
};
use super::{
    offset_recipe::OffsetRecipe,
    planar_loops::{Polygon, nested_regions},
};
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::vec3;

const GEOM_EPS: f64 = 1e-12;
const SMOOTH_BOUNDARY_SAMPLES: usize = 160;

/// Build a trimmed planar B-Rep sheet body enclosed by closed curves in one plane.
///
/// Verifies closure and planarity against the best-fit PCA/Newell plane of the first loop within
/// `planarity_tol`, constructs a bounding planar `NurbsSurfacePatch`, projects the loops into 2D
/// UV space, and trims. A loop in another loop is a hole, and a loop in a hole is one more face.
///
/// Example: `let body = set_planar(&[closed_circle], 1e-4)?;`
pub fn set_planar(loops: &[NurbsCurve3D], planarity_tol: f64) -> Result<BrepBodyModel, String> {
    let [boundary, others @ ..] = loops else {
        return Err("set_planar with 0 loops: expected one closed curve or more".into());
    };
    let (first, centroid, normal) = validate_planar_boundary(boundary, planarity_tol)?;
    let mut samples = vec![first];
    for other in others {
        check_boundary_closure(other, planarity_tol)?;
        let points = sample_closed_boundary(other)?;
        check_plane_deviation(&points, centroid, normal, planarity_tol)?;
        samples.push(points);
    }
    trim_plane_to_loops(&samples, centroid, normal)
}

fn trim_plane_to_loops(
    samples: &[Vec<[f64; 3]>],
    centroid: [f64; 3],
    normal: [f64; 3],
) -> Result<BrepBodyModel, String> {
    let u_axis = orthogonal_unit(normal);
    let v_axis = vec3::normalize(vec3::cross(normal, u_axis), GEOM_EPS)
        .ok_or_else(|| "set_planar failed to construct orthonormal plane frame".to_string())?;
    let frame = (centroid, u_axis, v_axis);
    let (xy, bounds) = project_to_plane_bounds(samples, frame)?;
    let (plane_patch, loops) = build_bounded_plane_and_uv(frame, &xy, bounds)?;
    trim_surface_to_regions(&plane_patch, &nested_regions(&loops)?)
        .map_err(|e| format!("set_planar trim failed: {e}"))
}

type PlanarBoundaryFit = (Vec<[f64; 3]>, [f64; 3], [f64; 3]);

fn validate_planar_boundary(
    boundary: &NurbsCurve3D,
    tol: f64,
) -> Result<PlanarBoundaryFit, String> {
    if !tol.is_finite() || tol <= 0.0 {
        return Err(format!(
            "set_planar planarity_tol ({tol}) must be finite and > 0"
        ));
    }
    check_boundary_closure(boundary, tol)?;
    let samples = sample_closed_boundary(boundary)?;
    let (centroid, normal) = best_fit_plane(&samples)?;
    check_plane_deviation(&samples, centroid, normal, tol)?;
    Ok((samples, centroid, normal))
}

fn check_plane_deviation(
    samples: &[[f64; 3]],
    centroid: [f64; 3],
    normal: [f64; 3],
    tol: f64,
) -> Result<(), String> {
    let max_dev = samples
        .iter()
        .map(|&p| vec3::dot(vec3::sub(p, centroid), normal).abs())
        .fold(0.0_f64, f64::max);
    if max_dev > tol {
        return Err(format!(
            "set_planar boundary out-of-plane deviation {max_dev:.3e} exceeds tolerance {tol:.3e}"
        ));
    }
    Ok(())
}

fn check_boundary_closure(boundary: &NurbsCurve3D, planarity_tol: f64) -> Result<(), String> {
    let (t0, t1) = boundary.domain();
    let closure_gap = vec3::norm(vec3::sub(boundary.eval(t1), boundary.eval(t0)));
    let closure_tol = planarity_tol.max(crate::tolerances::GEOMETRIC_COINCIDENCE_TOL);
    if closure_gap > closure_tol {
        return Err(format!(
            "set_planar boundary curve is not closed: endpoint gap {closure_gap:.3e} > {closure_tol:.3e}"
        ));
    }
    Ok(())
}

type PlaneFrame = ([f64; 3], [f64; 3], [f64; 3]);
/// The polygon of each loop in the plane, and the bounds of all of them.
type PlaneLoops = (Vec<Polygon>, [f64; 4]);

fn project_to_plane_bounds(
    samples: &[Vec<[f64; 3]>],
    (centroid, u_axis, v_axis): PlaneFrame,
) -> Result<PlaneLoops, String> {
    let project = |&p: &[f64; 3]| {
        let rel = vec3::sub(p, centroid);
        [vec3::dot(rel, u_axis), vec3::dot(rel, v_axis)]
    };
    let polygon = |points: &Vec<[f64; 3]>| points.iter().map(project).collect();
    let xy: Vec<Polygon> = samples.iter().map(polygon).collect();
    let tol = crate::tolerances::DIRECTION_TOL;
    let is_thin = |b: [f64; 4]| b[1] - b[0] < tol || b[3] - b[2] < tol;
    if xy.iter().any(|polygon| is_thin(xy_bounds(polygon))) {
        return Err("set_planar boundary encloses degenerate zero-area region".into());
    }
    let bounds = xy_bounds(&xy.concat());
    Ok((xy, bounds))
}

fn xy_bounds(xy: &[[f64; 2]]) -> [f64; 4] {
    let init = [
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    xy.iter().fold(init, |[x0, x1, y0, y1], &[x, y]| {
        [x0.min(x), x1.max(x), y0.min(y), y1.max(y)]
    })
}

/// A plane that is larger than the bounds, and the loops in its parameters.
fn build_bounded_plane_and_uv(
    (centroid, u_axis, v_axis): PlaneFrame,
    xy: &[Polygon],
    [x_min, x_max, y_min, y_max]: [f64; 4],
) -> Result<(NurbsSurfacePatch, Vec<Polygon>), String> {
    let (sx, sy) = (x_max - x_min, y_max - y_min);
    let pad = 0.1 * sx.max(sy).max(0.1);
    let (u0, v0, w, h) = (x_min - pad, y_min - pad, sx + 2.0 * pad, sy + 2.0 * pad);
    let offset = vec3::add(vec3::scale(u_axis, u0), vec3::scale(v_axis, v0));
    let origin = vec3::add(centroid, offset);
    let patch = primitive_plane(origin, u_axis, v_axis, w, h).map_err(|e| e.to_string())?;
    let to_uv = |[x, y]: &[f64; 2]| [(x - u0) / w, (y - v0) / h];
    let uv = xy.iter().map(|it| it.iter().map(to_uv).collect());
    Ok((patch, uv.collect()))
}

/// The exact offset of a surface, which a NURBS surface can only approach.
pub(super) struct OffsetRule<'a> {
    source: &'a NurbsSurfacePatch,
    distances: OffsetDistances,
}

/// The distance of an offset in cm along the normal.
#[derive(Clone, Copy, Debug)]
pub(super) enum OffsetDistances {
    Constant(f64),
    /// At the corners (U min, V min), (U max, V min), (U max, V max) and (U min, V max). Between them
    /// the distance is bilinear in U and V.
    Corners([f64; 4]),
}

impl OffsetDistances {
    fn is_finite(&self) -> bool {
        match self {
            Self::Constant(distance) => distance.is_finite(),
            Self::Corners(distances) => distances.iter().all(|one| one.is_finite()),
        }
    }
}

impl<'a> OffsetRule<'a> {
    pub(super) fn new(
        source: &'a NurbsSurfacePatch,
        distances: OffsetDistances,
    ) -> Result<Self, String> {
        match distances.is_finite() {
            true => Ok(Self { source, distances }),
            false => Err(format!(
                "offset distance {distances:?}: expected a finite length"
            )),
        }
    }

    /// The place of the offset over the parameters U and V.
    pub(super) fn point(&self, u: f64, v: f64) -> Result<[f64; 3], String> {
        self.moved(self.source.eval(u, v), u, v)
    }

    /// Move `at` as the offset moves the place of the source at U and V.
    pub(super) fn moved(&self, at: [f64; 3], u: f64, v: f64) -> Result<[f64; 3], String> {
        let normal = safe_surface_normal(self.source, u, v)?;
        Ok(vec3::add(at, vec3::scale(normal, self.distance_at(u, v))))
    }

    fn distance_at(&self, u: f64, v: f64) -> f64 {
        let [low, right, high, left] = match self.distances {
            OffsetDistances::Constant(distance) => return distance,
            OffsetDistances::Corners(distances) => distances,
        };
        let share = |at: f64, (start, end): (f64, f64)| (at - start) / (end - start);
        let [s, t] = [
            share(u, self.source.u_domain()),
            share(v, self.source.v_domain()),
        ];
        (1.0 - t) * ((1.0 - s) * low + s * right) + t * ((1.0 - s) * left + s * high)
    }
}

/// Offset a NURBS surface along its unit normal by a constant signed `distance` (`cm`).
///
/// The offset is `S(u, v) + distance * n(u, v)` within 0.01 mm. It keeps the degrees and the knots
/// of the source when they are sufficient for that, and it gets more spans when they are not.
///
/// Example: `let off = offset_surface(&patch, 1.5)?;`
pub fn offset_surface(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, String> {
    OffsetRecipe::default().offset(patch, distance)
}

fn sample_closed_boundary(boundary: &NurbsCurve3D) -> Result<Vec<[f64; 3]>, String> {
    let pts = if boundary.degree == 1 && boundary.weights.is_none() {
        sample_polyline_boundary(&boundary.control_points)
    } else {
        sample_smooth_boundary(boundary)
    };
    if pts.len() < 3 {
        return Err(format!(
            "set_planar boundary needs at least 3 distinct points, got {}",
            pts.len()
        ));
    }
    Ok(pts)
}

fn sample_polyline_boundary(cvs: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let mut pts = Vec::new();
    for &p in cvs {
        push_distinct_point(&mut pts, p);
    }
    if let (Some(&first), Some(&last)) = (pts.first(), pts.last())
        && pts.len() >= 2
        && vec3::norm(vec3::sub(last, first)) <= crate::tolerances::SOLVER_RELATIVE_TOL
    {
        pts.pop();
    }
    pts
}

pub(super) fn sample_smooth_boundary(boundary: &NurbsCurve3D) -> Vec<[f64; 3]> {
    let (t0, t1) = boundary.domain();
    let even = |i: usize| t0 + (t1 - t0) * (i as f64) / (SMOOTH_BOUNDARY_SAMPLES as f64);
    let mut places: Vec<f64> = (0..SMOOTH_BOUNDARY_SAMPLES).map(even).collect();
    places.extend(corner_parameters(boundary));
    places.sort_by(f64::total_cmp);
    let mut pts = Vec::new();
    for t in places {
        push_distinct_point(&mut pts, boundary.eval(t));
    }
    pts
}

/// The interior knots where the direction of the curve can change at once. The even samples do not
/// hit the corners of a loop that is joined from several curves.
fn corner_parameters(boundary: &NurbsCurve3D) -> Vec<f64> {
    let (t0, t1) = boundary.domain();
    let mut knots = boundary.knots.clone();
    knots.dedup();
    let count = |knot: f64| {
        boundary
            .knots
            .iter()
            .filter(|other| **other == knot)
            .count()
    };
    let is_corner = |knot: &f64| t0 < *knot && *knot < t1 && count(*knot) >= boundary.degree;
    knots.into_iter().filter(is_corner).collect()
}

fn push_distinct_point(pts: &mut Vec<[f64; 3]>, p: [f64; 3]) {
    if pts.last().is_some_and(|&prev| {
        vec3::norm(vec3::sub(p, prev)) <= crate::tolerances::SOLVER_RELATIVE_TOL
    }) {
        return;
    }
    pts.push(p);
}

pub(super) fn best_fit_plane(points: &[[f64; 3]]) -> Result<([f64; 3], [f64; 3]), String> {
    let centroid = points_centroid(points);
    let newell = newell_normal(points, centroid);
    let cov = covariance_3x3(points, centroid);
    let mut normal = smallest_eigenvector_3x3(cov);
    if vec3::norm(normal) <= GEOM_EPS {
        normal = vec3::normalize(newell, GEOM_EPS)
            .ok_or_else(|| "set_planar boundary points are collinear or degenerate".to_string())?;
    } else if vec3::norm(newell) > GEOM_EPS && vec3::dot(normal, newell) < 0.0 {
        normal = vec3::scale(normal, -1.0);
    }
    Ok((centroid, normal))
}

fn points_centroid(points: &[[f64; 3]]) -> [f64; 3] {
    let inv = 1.0 / points.len() as f64;
    let sum = points.iter().fold([0.0; 3], |acc, &p| vec3::add(acc, p));
    vec3::scale(sum, inv)
}

fn newell_normal(points: &[[f64; 3]], centroid: [f64; 3]) -> [f64; 3] {
    let mut newell = [0.0; 3];
    for i in 0..points.len() {
        let a = vec3::sub(points[i], centroid);
        let b = vec3::sub(points[(i + 1) % points.len()], centroid);
        newell[0] += (a[1] - b[1]) * (a[2] + b[2]);
        newell[1] += (a[2] - b[2]) * (a[0] + b[0]);
        newell[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    newell
}

fn covariance_3x3(points: &[[f64; 3]], centroid: [f64; 3]) -> [[f64; 3]; 3] {
    let mut cov = [[0.0_f64; 3]; 3];
    for &p in points {
        let d = vec3::sub(p, centroid);
        for r in 0..3 {
            for c in 0..3 {
                cov[r][c] += d[r] * d[c];
            }
        }
    }
    cov
}

/// Jacobi eigensolver for a 3x3 symmetric matrix, returning the unit eigenvector
/// corresponding to the smallest eigenvalue.
pub(super) fn smallest_eigenvector_3x3(mut a: [[f64; 3]; 3]) -> [f64; 3] {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..24 {
        let (p, q, max_off) = max_off_diagonal_3x3(&a);
        if max_off < crate::tolerances::MACHINE_GUARD_TOL {
            break;
        }
        jacobi_rotate_3x3(&mut a, &mut v, p, q);
    }
    let min_idx = (1..3).fold(0, |m, i| if a[i][i] < a[m][m] { i } else { m });
    vec3::normalize([v[0][min_idx], v[1][min_idx], v[2][min_idx]], GEOM_EPS)
        .unwrap_or([0.0, 0.0, 1.0])
}

fn max_off_diagonal_3x3(a: &[[f64; 3]; 3]) -> (usize, usize, f64) {
    let (mut p, mut q, mut max_off) = (0, 1, a[0][1].abs());
    for (i, j) in [(0, 2), (1, 2)] {
        if a[i][j].abs() > max_off {
            (p, q, max_off) = (i, j, a[i][j].abs());
        }
    }
    (p, q, max_off)
}

fn jacobi_rotate_3x3(a: &mut [[f64; 3]; 3], v: &mut [[f64; 3]; 3], p: usize, q: usize) {
    let (app, aqq, apq) = (a[p][p], a[q][q], a[p][q]);
    let tau = (aqq - app) / (2.0 * apq);
    let t = tau.signum() / (tau.abs() + (1.0 + tau * tau).sqrt());
    let (c, s) = (1.0 / (1.0 + t * t).sqrt(), t / (1.0 + t * t).sqrt());
    (a[p][p], a[q][q], a[p][q], a[q][p]) = (app - t * apq, aqq + t * apq, 0.0, 0.0);
    let r = 3 - p - q;
    let (arp, arq) = (a[r][p], a[r][q]);
    (a[r][p], a[p][r]) = (c * arp - s * arq, c * arp - s * arq);
    (a[r][q], a[q][r]) = (s * arp + c * arq, s * arp + c * arq);
    for row in v {
        let (vp, vq) = (row[p], row[q]);
        (row[p], row[q]) = (c * vp - s * vq, s * vp + c * vq);
    }
}

fn safe_surface_normal(patch: &NurbsSurfacePatch, u: f64, v: f64) -> Result<[f64; 3], String> {
    if let Some(n) = patch.normal(u, v) {
        return Ok(n);
    }
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let uc = 0.5 * (u_min + u_max);
    let vc = 0.5 * (v_min + v_max);
    for &eps in &[1e-4, 1e-3, 1e-2] {
        let nu = u + (uc - u) * eps;
        let nv = v + (vc - v) * eps;
        if let Some(n) = patch.normal(nu, nv) {
            return Ok(n);
        }
    }
    Err(format!(
        "surface normal is degenerate near ({u:.4}, {v:.4})"
    ))
}
