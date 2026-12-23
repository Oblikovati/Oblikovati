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
    let seg_angle = sweep / n_segs as f64;
    let half_angle = 0.5 * seg_angle;
    let w_mid = half_angle.cos();
    let shoulder_r = radius / w_mid;

    let mut poles = Vec::with_capacity(2 * n_segs + 1);
    let mut weights = Vec::with_capacity(2 * n_segs + 1);
    let circle_pt = |ang: f64, r: f64| {
        vec3::add(
            center,
            vec3::add(
                vec3::scale(u_hat, r * ang.cos()),
                vec3::scale(v_hat, r * ang.sin()),
            ),
        )
    };

    poles.push(circle_pt(0.0, radius));
    weights.push(1.0);
    for seg in 0..n_segs {
        let a_mid = (seg as f64 + 0.5) * seg_angle;
        let a_end = (seg + 1) as f64 * seg_angle;
        poles.push(circle_pt(a_mid, shoulder_r));
        weights.push(w_mid);
        let end_pt = if seg + 1 == n_segs && (sweep - TAU).abs() <= GEOM_EPS {
            poles[0]
        } else {
            circle_pt(a_end, radius)
        };
        poles.push(end_pt);
        weights.push(1.0);
    }

    let mut knots = Vec::with_capacity(2 * n_segs + 4);
    knots.extend([0.0, 0.0, 0.0]);
    for seg in 1..n_segs {
        let k = seg as f64 / n_segs as f64;
        knots.push(k);
        knots.push(k);
    }
    knots.extend([1.0, 1.0, 1.0]);
    NurbsCurve3D::from_explicit(2, poles, Some(weights), knots)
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
    let normal = least_axis(evals, evecs);
    let [x, y, z] = normal;
    let backward = [z, y, x]
        .iter()
        .find(|cell| **cell != 0.0)
        .is_some_and(|cell| *cell < 0.0);
    Ok((
        centroid,
        if backward {
            vec3::scale(normal, -1.0)
        } else {
            normal
        },
    ))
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
    let mut centroid = [0.0; 3];
    for &p in points {
        centroid = vec3::add(centroid, vec3::scale(p, inv_n));
    }

    let mut cov = [[0.0_f64; 3]; 3];
    for &p in points {
        let d = vec3::sub(p, centroid);
        for i in 0..3 {
            for j in 0..3 {
                cov[i][j] += d[i] * d[j];
            }
        }
    }

    let (evals, evecs) = jacobi_eigen_3x3(cov);
    Ok((centroid, evals, evecs))
}

/// Symmetric 3x3 Jacobi eigendecomposition returning `(eigenvalues, eigenvectors_as_columns)`.
fn jacobi_eigen_3x3(mut a: [[f64; 3]; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..32 {
        let (mut p, mut q, mut max_off) = (0, 1, a[0][1].abs());
        for (i, j) in [(0, 2), (1, 2)] {
            if a[i][j].abs() > max_off {
                p = i;
                q = j;
                max_off = a[i][j].abs();
            }
        }
        if max_off <= crate::tolerances::MACHINE_GUARD_TOL {
            break;
        }
        let tau = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
        let t = if tau >= 0.0 {
            1.0 / (tau + (1.0 + tau * tau).sqrt())
        } else {
            -1.0 / (-tau + (1.0 + tau * tau).sqrt())
        };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;

        let app = a[p][p];
        let aqq = a[q][q];
        let apq = a[p][q];
        a[p][p] = app - t * apq;
        a[q][q] = aqq + t * apq;
        a[p][q] = 0.0;
        a[q][p] = 0.0;
        let r = 3 - p - q;
        let arp = a[r][p];
        let arq = a[r][q];
        a[r][p] = c * arp - s * arq;
        a[p][r] = a[r][p];
        a[r][q] = s * arp + c * arq;
        a[q][r] = a[r][q];
        for row in &mut v {
            let vrp = row[p];
            let vrq = row[q];
            row[p] = c * vrp - s * vrq;
            row[q] = s * vrp + c * vrq;
        }
    }
    ([a[0][0], a[1][1], a[2][2]], v)
}

/// Apply the minimal-angle 3D rotation mapping unit vector `from_dir` to unit vector `to_dir`.
pub(crate) fn rotate_vector_minimal(v: [f64; 3], from_dir: [f64; 3], to_dir: [f64; 3]) -> [f64; 3] {
    let cos_t = vec3::dot(from_dir, to_dir).clamp(-1.0, 1.0);
    if cos_t > 1.0 - crate::tolerances::SUB_PARAMETRIC_TOL {
        return v;
    }
    if cos_t < -1.0 + crate::tolerances::SUB_PARAMETRIC_TOL {
        let (axis, _) = orthonormal_basis(from_dir);
        let proj = vec3::scale(axis, 2.0 * vec3::dot(v, axis));
        return vec3::sub(proj, v);
    }
    let cross = vec3::cross(from_dir, to_dir);
    let sin_t = vec3::norm(cross);
    let axis = vec3::scale(cross, 1.0 / sin_t);
    let term1 = vec3::scale(v, cos_t);
    let term2 = vec3::scale(vec3::cross(axis, v), sin_t);
    let term3 = vec3::scale(axis, vec3::dot(axis, v) * (1.0 - cos_t));
    vec3::add(vec3::add(term1, term2), term3)
}

/// Centripetal chord-length parameterization on `[0.0, 1.0]` for `points`.
pub(crate) fn centripetal_params(points: &[[f64; 3]]) -> Result<Vec<f64>, String> {
    if points.len() < 2 {
        return Err("at least 2 points are required for parameterization".into());
    }
    for (idx, &p) in points.iter().enumerate() {
        validate_point(p, &format!("points[{idx}]"))?;
    }
    let mut cum = Vec::with_capacity(points.len());
    cum.push(0.0);
    for pair in points.windows(2) {
        let d = vec3::dist(pair[0], pair[1]);
        if d <= GEOM_EPS {
            return Err("consecutive data points coincide".into());
        }
        cum.push(cum.last().copied().unwrap_or(0.0) + d.sqrt());
    }
    let total = *cum.last().unwrap_or(&1.0);
    let last_idx = cum.len() - 1;
    let mut params: Vec<f64> = cum.into_iter().map(|c| c / total).collect();
    params[0] = 0.0;
    params[last_idx] = 1.0;
    Ok(params)
}

/// Piegl & Tiller eq. (9.69) knot vector for least-squares curve approximation.
pub(crate) fn approx_knots_piegl_969(params: &[f64], degree: usize, num_ctrl: usize) -> Vec<f64> {
    let m_last = params.len() - 1;
    let n_last = num_ctrl - 1;
    let mut knots = Vec::with_capacity(num_ctrl + degree + 1);
    knots.extend(std::iter::repeat_n(0.0, degree + 1));
    let d = (m_last + 1) as f64 / (n_last - degree + 1) as f64;
    for j in 1..=(n_last - degree) {
        let jd = j as f64 * d;
        let i = (jd.floor() as usize).min(m_last - 1);
        let alpha = jd - i as f64;
        knots.push((1.0 - alpha) * params[i.saturating_sub(1)] + alpha * params[i]);
    }
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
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
    let (ta0, ta1) = curve_a.domain();
    let (tb0, tb1) = curve_b.domain();
    let samples = 48usize;
    let mut best_u = ta0;
    let mut best_v = tb0;
    let mut best_d2 = f64::INFINITY;
    for i in 0..=samples {
        let u = ta0 + (ta1 - ta0) * (i as f64 / samples as f64);
        let pa = curve_a.eval(u);
        for j in 0..=samples {
            let v = tb0 + (tb1 - tb0) * (j as f64 / samples as f64);
            let d2 = vec3::dist_sq(pa, curve_b.eval(v));
            if d2 < best_d2 {
                best_d2 = d2;
                best_u = u;
                best_v = v;
            }
        }
    }

    let mut u = best_u;
    let mut v = best_v;
    for _ in 0..24 {
        let diff = vec3::sub(curve_a.eval(u), curve_b.eval(v));
        let f0 = vec3::dot(diff, e_u);
        let f1 = vec3::dot(diff, e_v);
        if f0 * f0 + f1 * f1 <= crate::tolerances::SQUARED_PARAMETRIC_TOL {
            break;
        }
        let da = curve_a.d1(u);
        let db = curve_b.d1(v);
        let Some((du, dv)) = solve_2x2(
            vec3::dot(da, e_u),
            -vec3::dot(db, e_u),
            vec3::dot(da, e_v),
            -vec3::dot(db, e_v),
            -f0,
            -f1,
        ) else {
            break;
        };
        u = (u + du).clamp(ta0, ta1);
        v = (v + dv).clamp(tb0, tb1);
    }

    let gap = vec3::dist(curve_a.eval(u), curve_b.eval(v));
    if gap > 1e-4 {
        return Err(format!(
            "curves do not intersect within tolerance (min gap {gap:.3e})"
        ));
    }
    Ok((u, v))
}
