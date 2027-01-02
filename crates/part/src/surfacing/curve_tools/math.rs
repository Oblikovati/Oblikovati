// SPDX-License-Identifier: GPL-2.0-only
//! Internal geometric helpers for curve editing and keypoint parity tools (#4250, #4254).

use crate::surfacing::curves::NurbsCurve3D;
use crate::vec3;
use std::f64::consts::{FRAC_PI_2, TAU};

pub(crate) const GEOM_EPS: f64 = 1e-12;
pub(crate) const PLANE_TOL: f64 = 1e-5;

pub(crate) fn validate_point(p: [f64; 3], label: &str) -> Result<(), String> {
    if p.iter().any(|c| !c.is_finite()) {
        return Err(format!("{label} has non-finite coordinates {p:?}"));
    }
    Ok(())
}

pub(crate) fn orthonormal_basis(normal: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let ref_vec = if normal[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u_hat = vec3::normalize(vec3::cross(ref_vec, normal), GEOM_EPS).unwrap_or([1.0, 0.0, 0.0]);
    let v_hat = vec3::cross(normal, u_hat);
    (u_hat, v_hat)
}

/// Build an exact rational quadratic NURBS circular arc in `(u_hat, v_hat)` of sweep `(0, 2*pi]`.
pub(crate) fn build_rational_arc(
    center: [f64; 3],
    u_hat: [f64; 3],
    v_hat: [f64; 3],
    radius: f64,
    sweep: f64,
) -> Result<NurbsCurve3D, String> {
    if !radius.is_finite() || radius <= GEOM_EPS {
        return Err(format!("arc radius {radius} must be finite and positive"));
    }
    if !sweep.is_finite() || sweep <= GEOM_EPS || sweep > TAU + GEOM_EPS {
        return Err(format!("arc sweep {sweep} must lie in (0, 2*pi]"));
    }
    let n_segs = (sweep / FRAC_PI_2).ceil().clamp(1.0, 4.0) as usize;
    let (poles, weights) = rational_arc_poles((center, u_hat, v_hat), (radius, sweep, n_segs));
    let knots = rational_arc_knots(n_segs);
    NurbsCurve3D::from_explicit(2, poles, Some(weights), knots)
}

fn rational_arc_poles(
    frame: ([f64; 3], [f64; 3], [f64; 3]),
    (radius, sweep, n_segs): (f64, f64, usize),
) -> (Vec<[f64; 3]>, Vec<f64>) {
    let (seg_angle, first) = (sweep / n_segs as f64, arc_circle_pt(frame, 0.0, radius));
    let w_mid = (0.5 * seg_angle).cos();
    let (mut poles, mut weights) = (vec![first], vec![1.0]);
    for seg in 0..n_segs {
        let (a_mid, a_end) = ((seg as f64 + 0.5) * seg_angle, (seg + 1) as f64 * seg_angle);
        poles.push(arc_circle_pt(frame, a_mid, radius / w_mid));
        poles.push(arc_circle_pt(frame, a_end, radius));
        weights.extend([w_mid, 1.0]);
    }
    if (sweep - TAU).abs() <= GEOM_EPS
        && let Some(last) = poles.last_mut()
    {
        *last = first;
    }
    (poles, weights)
}

fn arc_circle_pt(
    (center, u_hat, v_hat): ([f64; 3], [f64; 3], [f64; 3]),
    ang: f64,
    r: f64,
) -> [f64; 3] {
    vec3::add(
        center,
        vec3::add(
            vec3::scale(u_hat, r * ang.cos()),
            vec3::scale(v_hat, r * ang.sin()),
        ),
    )
}

fn rational_arc_knots(n_segs: usize) -> Vec<f64> {
    let mut knots = vec![0.0, 0.0, 0.0];
    for seg in 1..n_segs {
        let k = seg as f64 / n_segs as f64;
        knots.extend([k, k]);
    }
    knots.extend([1.0, 1.0, 1.0]);
    knots
}

// tol:relative — largest ratio of the second to the first principal variance of points on one line.
const COLLINEAR_SPREAD_RATIO: f64 = 1.0e-12;

/// The centroid and the unit normal of the plane through a set of points. Points on one line have
/// no single plane, thus they are refused. The largest-axis-first sign makes the normal stable.
pub(crate) fn plane_through(points: &[[f64; 3]]) -> Result<([f64; 3], [f64; 3]), String> {
    let (centroid, evals, evecs) = principal_axes(points)?;
    let mut spread = evals;
    spread.sort_by(f64::total_cmp);
    if spread[1] <= spread[2] * COLLINEAR_SPREAD_RATIO {
        return Err(format!(
            "{} points: expected at least 3 points that are not on one line",
            points.len()
        ));
    }
    Ok((centroid, canonical_normal_sign(least_axis(evals, evecs))))
}

fn canonical_normal_sign(normal: [f64; 3]) -> [f64; 3] {
    let backward = [normal[2], normal[1], normal[0]]
        .iter()
        .find(|c| **c != 0.0)
        .is_some_and(|c| *c < 0.0);
    if backward {
        vec3::scale(normal, -1.0)
    } else {
        normal
    }
}

/// Compute centroid and best-fit PCA plane normal via 3x3 symmetric Jacobi eigendecomposition.
pub(crate) fn best_fit_plane(points: &[[f64; 3]]) -> Result<([f64; 3], [f64; 3]), String> {
    let (centroid, evals, evecs) = principal_axes(points)?;
    Ok((centroid, least_axis(evals, evecs)))
}

/// The direction in which the points have the smallest variance.
fn least_axis(evals: [f64; 3], evecs: [[f64; 3]; 3]) -> [f64; 3] {
    let least = (1..3).fold(
        0,
        |least, i| if evals[i] < evals[least] { i } else { least },
    );
    let normal = evecs.map(|row| row[least]);
    vec3::normalize(normal, GEOM_EPS).unwrap_or([0.0, 0.0, 1.0])
}

type PrincipalAxes = ([f64; 3], [f64; 3], [[f64; 3]; 3]);

/// The centroid, the variances, and their directions as columns.
fn principal_axes(points: &[[f64; 3]]) -> Result<PrincipalAxes, String> {
    if points.is_empty() {
        return Err("cannot compute best-fit plane of empty point set".into());
    }
    let inv_n = 1.0 / points.len() as f64;
    let centroid = points
        .iter()
        .fold([0.0; 3], |acc, &p| vec3::add(acc, vec3::scale(p, inv_n)));
    let cov = covariance_3x3(points, centroid);
    let (evals, evecs) = jacobi_eigen_3x3(cov);
    Ok((centroid, evals, evecs))
}

fn covariance_3x3(points: &[[f64; 3]], centroid: [f64; 3]) -> [[f64; 3]; 3] {
    let mut cov = [[0.0_f64; 3]; 3];
    for &p in points {
        let d = vec3::sub(p, centroid);
        for i in 0..3 {
            for j in 0..3 {
                cov[i][j] += d[i] * d[j];
            }
        }
    }
    cov
}

/// Symmetric 3x3 Jacobi eigendecomposition returning `(eigenvalues, eigenvectors_as_columns)`.
fn jacobi_eigen_3x3(mut a: [[f64; 3]; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..32 {
        let (p, q, max_off) = max_off_diag_3x3(&a);
        if max_off <= crate::tolerances::MACHINE_GUARD_TOL {
            break;
        }
        apply_jacobi_rotation(&mut a, &mut v, p, q);
    }
    ([a[0][0], a[1][1], a[2][2]], v)
}

fn max_off_diag_3x3(a: &[[f64; 3]; 3]) -> (usize, usize, f64) {
    let (mut p, mut q, mut max_off) = (0, 1, a[0][1].abs());
    for (i, j) in [(0, 2), (1, 2)] {
        if a[i][j].abs() > max_off {
            (p, q, max_off) = (i, j, a[i][j].abs());
        }
    }
    (p, q, max_off)
}

fn apply_jacobi_rotation(a: &mut [[f64; 3]; 3], v: &mut [[f64; 3]; 3], p: usize, q: usize) {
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

pub(crate) fn solve_2x2(
    a00: f64,
    a01: f64,
    a10: f64,
    a11: f64,
    b0: f64,
    b1: f64,
) -> Option<(f64, f64)> {
    let det = a00 * a11 - a01 * a10;
    if !det.is_finite() || det.abs() <= crate::tolerances::SQUARED_LENGTH_TOL {
        return None;
    }
    Some(((b0 * a11 - b1 * a01) / det, (a00 * b1 - a10 * b0) / det))
}

/// Locate a planar intersection `(u, v)` between two coplanar curves in basis `(e_u, e_v)`.
pub(crate) fn find_planar_intersection(
    curve_a: &NurbsCurve3D,
    curve_b: &NurbsCurve3D,
    e_u: [f64; 3],
    e_v: [f64; 3],
) -> Result<(f64, f64), String> {
    let seed = coarse_closest_params(curve_a, curve_b);
    let (u, v) = refine_planar_intersection(curve_a, curve_b, (e_u, e_v), seed);
    let gap = vec3::dist(curve_a.eval(u), curve_b.eval(v));
    if gap > 1e-4 {
        return Err(format!(
            "curves do not intersect within tolerance (min gap {gap:.3e})"
        ));
    }
    Ok((u, v))
}

fn coarse_closest_params(curve_a: &NurbsCurve3D, curve_b: &NurbsCurve3D) -> (f64, f64) {
    let ((ta0, ta1), (tb0, tb1)) = (curve_a.domain(), curve_b.domain());
    let samples = 48usize;
    let (mut best_u, mut best_v, mut best_d2) = (ta0, tb0, f64::INFINITY);
    for i in 0..=samples {
        let u = ta0 + (ta1 - ta0) * (i as f64 / samples as f64);
        let pa = curve_a.eval(u);
        for j in 0..=samples {
            let v = tb0 + (tb1 - tb0) * (j as f64 / samples as f64);
            let d2 = vec3::dist_sq(pa, curve_b.eval(v));
            if d2 < best_d2 {
                (best_d2, best_u, best_v) = (d2, u, v);
            }
        }
    }
    (best_u, best_v)
}

fn refine_planar_intersection(
    curve_a: &NurbsCurve3D,
    curve_b: &NurbsCurve3D,
    basis: ([f64; 3], [f64; 3]),
    (mut u, mut v): (f64, f64),
) -> (f64, f64) {
    let ((ta0, ta1), (tb0, tb1)) = (curve_a.domain(), curve_b.domain());
    for _ in 0..24 {
        let Some((du, dv)) = planar_newton_step(curve_a, curve_b, basis, (u, v)) else {
            break;
        };
        (u, v) = ((u + du).clamp(ta0, ta1), (v + dv).clamp(tb0, tb1));
    }
    (u, v)
}

fn planar_newton_step(
    curve_a: &NurbsCurve3D,
    curve_b: &NurbsCurve3D,
    (e_u, e_v): ([f64; 3], [f64; 3]),
    (u, v): (f64, f64),
) -> Option<(f64, f64)> {
    let diff = vec3::sub(curve_a.eval(u), curve_b.eval(v));
    let (f0, f1) = (vec3::dot(diff, e_u), vec3::dot(diff, e_v));
    if f0 * f0 + f1 * f1 <= crate::tolerances::SQUARED_PARAMETRIC_TOL {
        return None;
    }
    let (da, db) = (curve_a.d1(u), curve_b.d1(v));
    let (j00, j01) = (vec3::dot(da, e_u), -vec3::dot(db, e_u));
    let (j10, j11) = (vec3::dot(da, e_v), -vec3::dot(db, e_v));
    solve_2x2(j00, j01, j10, j11, -f0, -f1)
}
