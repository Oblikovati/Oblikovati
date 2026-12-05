// SPDX-License-Identifier: GPL-2.0-only
//! Class-A NURBS curve editing operations: Boehm knot insertion, exact curve detaching,
//! exact degree elevation, arc-length rebuild, planar offset, and Laplacian fairing
//! (Milestone M49 P2, #4254).

use super::curve_math::{
    GEOM_EPS, KNOT_EPS, boehm_insert_once, closest_point_distance, compress_knots,
    count_knot_multiplicity, elevate_bezier_4d, from_homogeneous, sample_curve_at_arc_fractions,
    sample_curve_params_at_arc_fractions, snap_to_existing_knot, to_homogeneous,
};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::curves_math::{
    averaged_knots, basis_funs_ders, find_span, solve_linear_system_3d,
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const MIN_DEGREE: usize = 1;
const MAX_DEGREE: usize = 7;
const MIN_SPANS: usize = 1;
const MAX_SPANS: usize = 64;
const MIN_FAIR_ITERATIONS: usize = 1;
const MAX_FAIR_ITERATIONS: usize = 100;

/// Output of [`rebuild_curve`] containing the rebuilt curve and measured geometric deviation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurveRebuildResult {
    pub curve: NurbsCurve3D,
    /// Maximum Euclidean deviation between the original and rebuilt curves (database units `cm`).
    pub max_deviation: f64,
}

/// Insert knot `u` into `curve` `multiplicity` times using Boehm's algorithm in 4D homogeneous space.
/// Preserves the curve geometry identically (`< 1e-12`) for both rational and non-rational NURBS.
/// Example: `let refined = insert_curve_knot(&curve, 0.5, 1)?;`.
pub fn insert_curve_knot(
    curve: &NurbsCurve3D,
    u: f64,
    multiplicity: usize,
) -> Result<NurbsCurve3D, String> {
    if !u.is_finite() {
        return Err(format!("knot parameter {u} must be finite"));
    }
    if multiplicity == 0 {
        return Ok(curve.clone());
    }
    let (t_min, t_max) = curve.domain();
    if u <= t_min + KNOT_EPS || u >= t_max - KNOT_EPS {
        return Err(format!(
            "knot parameter {u} must lie strictly inside domain ({t_min}, {t_max})"
        ));
    }
    let u_snapped = snap_to_existing_knot(&curve.knots, u);
    let existing = count_knot_multiplicity(&curve.knots, u_snapped);
    if existing + multiplicity > curve.degree {
        return Err(format!(
            "inserting knot {u_snapped} {multiplicity} time(s) exceeds degree {} (existing multiplicity {existing})",
            curve.degree
        ));
    }
    let is_rational = curve.weights.is_some();
    let mut knots = curve.knots.clone();
    let mut pw = to_homogeneous(curve);
    for _ in 0..multiplicity {
        let (nk, np) = boehm_insert_once(curve.degree, &knots, &pw, u_snapped);
        knots = nk;
        pw = np;
    }
    from_homogeneous(curve.degree, knots, &pw, is_rational)
}

/// Split `curve` cleanly into two exact sub-curves `(left, right)` at parameter `u`.
/// `left` covers `[t_min, u]` and `right` covers `[u, t_max]` with identical geometry (`< 1e-12`).
/// Example: `let (left, right) = detach_curve_at(&curve, 0.5)?;`.
pub fn detach_curve_at(
    curve: &NurbsCurve3D,
    u: f64,
) -> Result<(NurbsCurve3D, NurbsCurve3D), String> {
    if !u.is_finite() {
        return Err(format!("detach parameter {u} must be finite"));
    }
    let (t_min, t_max) = curve.domain();
    if u <= t_min + KNOT_EPS || u >= t_max - KNOT_EPS {
        return Err(format!(
            "detach parameter {u} must lie strictly inside domain ({t_min}, {t_max})"
        ));
    }
    let u_snapped = snap_to_existing_knot(&curve.knots, u);
    let p = curve.degree;
    let existing = count_knot_multiplicity(&curve.knots, u_snapped);
    let refined = if existing < p {
        insert_curve_knot(curve, u_snapped, p - existing)?
    } else {
        curve.clone()
    };

    // Locate the last knot index equal to `u_snapped`; knots[(k - p + 1)..=k] are `p` copies of `u`.
    let k = refined
        .knots
        .iter()
        .rposition(|&kv| (kv - u_snapped).abs() <= KNOT_EPS)
        .ok_or_else(|| format!("internal error: inserted knot {u_snapped} not found"))?;
    let split_pole = k - p;

    let mut left_knots = Vec::with_capacity(k + 2);
    left_knots.extend_from_slice(&refined.knots[..=k]);
    left_knots.push(u_snapped);
    let left_cvs = refined.control_points[..=split_pole].to_vec();
    let left_weights = refined
        .weights
        .as_ref()
        .map(|ws| ws[..=split_pole].to_vec());

    let mut right_knots = Vec::with_capacity(refined.knots.len() - (k - p));
    right_knots.push(u_snapped);
    right_knots.extend_from_slice(&refined.knots[(k - p + 1)..]);
    let right_cvs = refined.control_points[split_pole..].to_vec();
    let right_weights = refined.weights.as_ref().map(|ws| ws[split_pole..].to_vec());

    let left = NurbsCurve3D::from_explicit(p, left_cvs, left_weights, left_knots)?;
    let right = NurbsCurve3D::from_explicit(p, right_cvs, right_weights, right_knots)?;
    Ok((left, right))
}

/// Elevate `curve` to `target_degree` (`curve.degree..=7`) via exact Bezier decomposition.
/// Preserves exact geometry (`< 1e-11`) for both rational and non-rational NURBS curves.
/// Example: `let quintic = elevate_curve_degree(&cubic, 5)?;`.
pub fn elevate_curve_degree(
    curve: &NurbsCurve3D,
    target_degree: usize,
) -> Result<NurbsCurve3D, String> {
    if !(MIN_DEGREE..=MAX_DEGREE).contains(&target_degree) {
        return Err(format!(
            "target degree {target_degree} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
        ));
    }
    if target_degree < curve.degree {
        return Err(format!(
            "target degree {target_degree} must be >= current degree {}",
            curve.degree
        ));
    }
    let delta = target_degree - curve.degree;
    if delta == 0 {
        return Ok(curve.clone());
    }

    let is_rational = curve.weights.is_some();
    let p = curve.degree;
    let (unique, mults) = compress_knots(&curve.knots);

    // Decompose into C0 Bezier segments by inserting every interior knot up to multiplicity `p`.
    let mut cur_knots = curve.knots.clone();
    let mut cur_pw = to_homogeneous(curve);
    for (&uk, &m) in unique.iter().zip(&mults).skip(1).take(unique.len() - 2) {
        for _ in m..p {
            let (nk, np) = boehm_insert_once(p, &cur_knots, &cur_pw, uk);
            cur_knots = nk;
            cur_pw = np;
        }
    }

    let num_segs = unique.len() - 1;
    let mut elev_pw = Vec::with_capacity(num_segs * target_degree + 1);
    for seg in 0..num_segs {
        let start = seg * p;
        let bez = &cur_pw[start..=start + p];
        let elevated = elevate_bezier_4d(bez, p, delta);
        if seg == 0 {
            elev_pw.extend_from_slice(&elevated);
        } else {
            elev_pw.extend_from_slice(&elevated[1..]);
        }
    }

    let mut elev_knots = Vec::with_capacity(elev_pw.len() + target_degree + 1);
    for (idx, &uk) in unique.iter().enumerate() {
        let mult = if idx == 0 || idx == unique.len() - 1 {
            target_degree + 1
        } else {
            target_degree
        };
        elev_knots.extend(std::iter::repeat_n(uk, mult));
    }

    from_homogeneous(target_degree, elev_knots, &elev_pw, is_rational)
}

/// Rebuild `curve` with `target_degree` and `target_spans` via uniform arc-length resampling
/// and global B-spline interpolation on an averaged `[0, 1]` knot vector.
/// Example: `let res = rebuild_curve(&curve, 3, 6)?;`.
pub fn rebuild_curve(
    curve: &NurbsCurve3D,
    target_degree: usize,
    target_spans: usize,
) -> Result<CurveRebuildResult, String> {
    if !(MIN_DEGREE..=MAX_DEGREE).contains(&target_degree) {
        return Err(format!(
            "target degree {target_degree} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
        ));
    }
    if !(MIN_SPANS..=MAX_SPANS).contains(&target_spans) {
        return Err(format!(
            "span count ({target_spans}) must be between {MIN_SPANS} and {MAX_SPANS}"
        ));
    }
    let num_poles = target_degree + target_spans;
    let uniform_params: Vec<f64> = (0..num_poles)
        .map(|i| i as f64 / (num_poles - 1) as f64)
        .collect();
    let knots = averaged_knots(&uniform_params, target_degree);

    let sample_pts = sample_curve_at_arc_fractions(curve, &uniform_params);
    let matrix = collocation_matrix(&uniform_params, target_degree, &knots);
    let cvs = solve_linear_system_3d(matrix, sample_pts)?;
    let rebuilt = NurbsCurve3D::from_explicit(target_degree, cvs, None, knots)?;

    let check_count = (target_spans * 16).max(65);
    let check_fracs: Vec<f64> = (0..check_count)
        .map(|i| i as f64 / (check_count - 1) as f64)
        .collect();
    let ref_params = sample_curve_params_at_arc_fractions(curve, &check_fracs);
    let mut max_deviation = 0.0_f64;
    for (&u, &t_init) in check_fracs.iter().zip(&ref_params) {
        let d = closest_point_distance(curve, rebuilt.eval(u), t_init);
        if d > max_deviation {
            max_deviation = d;
        }
    }

    Ok(CurveRebuildResult {
        curve: rebuilt,
        max_deviation,
    })
}

/// Offset a planar `curve` by `distance` (cm) in the plane perpendicular to `plane_normal`.
/// Positive distance shifts along `normalize(plane_normal x T(t))` (left normal in CCW XY).
/// Example: `let off = offset_curve_planar(&curve, [0., 0., 1.], 1.5)?;`.
pub fn offset_curve_planar(
    curve: &NurbsCurve3D,
    plane_normal: [f64; 3],
    distance: f64,
) -> Result<NurbsCurve3D, String> {
    if !distance.is_finite() {
        return Err(format!("offset distance {distance} must be finite"));
    }
    if plane_normal.iter().any(|c| !c.is_finite()) {
        return Err(format!(
            "plane_normal {plane_normal:?} must have finite coordinates"
        ));
    }
    let n_hat = vec3::normalize(plane_normal, GEOM_EPS)
        .ok_or_else(|| format!("plane_normal {plane_normal:?} must be non-zero"))?;
    if distance.abs() <= GEOM_EPS {
        return Ok(curve.clone());
    }

    let (t0, t1) = curve.domain();
    let out_deg = if curve.degree == 1 && curve.control_points.len() == 2 {
        1
    } else {
        curve.degree.clamp(MIN_DEGREE, 3)
    };
    let sample_count = if out_deg == 1 && curve.control_points.len() == 2 {
        2
    } else {
        (curve.control_points.len() * 4).clamp(out_deg + 1, 65)
    };

    let mut offset_pts = Vec::with_capacity(sample_count);
    for i in 0..sample_count {
        let frac = i as f64 / (sample_count - 1) as f64;
        let t = t0 + frac * (t1 - t0);
        let tangent = curve
            .unit_tangent(t)
            .ok_or_else(|| format!("degenerate tangent at parameter {t}"))?;
        let offset_dir = vec3::normalize(vec3::cross(n_hat, tangent), GEOM_EPS)
            .ok_or_else(|| format!("curve tangent at parameter {t} is parallel to plane_normal"))?;
        offset_pts.push(vec3::add(curve.eval(t), vec3::scale(offset_dir, distance)));
    }

    if out_deg == 1 && offset_pts.len() == 2 {
        return NurbsCurve3D::from_cvs(1, offset_pts, None);
    }
    NurbsCurve3D::interpolate_edit_points(out_deg, &offset_pts)
}

/// Fair (smooth) `curve` using discrete Laplacian / second-difference relaxation while
/// locking endpoints. Measurably reduces curvature variation and control-polygon oscillation.
/// Example: `let smooth = fair_curve(&noisy, 0.5, 10)?;`.
pub fn fair_curve(
    curve: &NurbsCurve3D,
    smoothing_factor: f64,
    iterations: usize,
) -> Result<NurbsCurve3D, String> {
    fair_curve_with_tangent_lock(curve, smoothing_factor, iterations, false)
}

/// Fair `curve` using discrete Laplacian relaxation with optional endpoint-tangent locking.
/// When `lock_end_tangents` is `true`, both endpoints and their adjacent CVs remain fixed.
/// Example: `let smooth = fair_curve_with_tangent_lock(&noisy, 0.5, 10, true)?;`.
pub fn fair_curve_with_tangent_lock(
    curve: &NurbsCurve3D,
    smoothing_factor: f64,
    iterations: usize,
    lock_end_tangents: bool,
) -> Result<NurbsCurve3D, String> {
    if !smoothing_factor.is_finite() || smoothing_factor <= 0.0 || smoothing_factor > 1.0 {
        return Err(format!(
            "smoothing_factor ({smoothing_factor}) must be finite and in (0.0, 1.0]"
        ));
    }
    if !(MIN_FAIR_ITERATIONS..=MAX_FAIR_ITERATIONS).contains(&iterations) {
        return Err(format!(
            "iterations ({iterations}) must be between {MIN_FAIR_ITERATIONS} and {MAX_FAIR_ITERATIONS}"
        ));
    }
    let n = curve.control_points.len();
    let lock_count = if lock_end_tangents { 2 } else { 1 };
    if n <= 2 * lock_count {
        return Ok(curve.clone());
    }

    let mut cur = curve.control_points.clone();
    for _ in 0..iterations {
        let prev = cur.clone();
        for i in lock_count..(n - lock_count) {
            let avg = vec3::scale(vec3::add(prev[i - 1], prev[i + 1]), 0.5);
            cur[i] = vec3::lerp(prev[i], avg, smoothing_factor);
        }
    }
    NurbsCurve3D::from_explicit(
        curve.degree,
        cur,
        curve.weights.clone(),
        curve.knots.clone(),
    )
}

pub(crate) fn greville_abscissae(n: usize, degree: usize, knots: &[f64]) -> Vec<f64> {
    (0..n)
        .map(|i| {
            let sum: f64 = knots[(i + 1)..=(i + degree)].iter().sum();
            sum / degree as f64
        })
        .collect()
}

pub(crate) fn collocation_matrix(params: &[f64], degree: usize, knots: &[f64]) -> Vec<Vec<f64>> {
    let n = params.len();
    let mut mat = vec![vec![0.0; n]; n];
    for (row, &u) in params.iter().enumerate() {
        let span = find_span(n - 1, degree, u, knots);
        let basis = basis_funs_ders(span, u, degree, 0, knots);
        for (j, &val) in basis[0].iter().enumerate() {
            mat[row][span - degree + j] = val;
        }
    }
    mat
}
