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
use crate::surfacing::curves_validate::{MAX_DEGREE, MIN_DEGREE};
use crate::vec3;
use serde::{Deserialize, Serialize};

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
    let u_s = validate_knot_multiplicity(curve, u, multiplicity)?;
    let pw = to_homogeneous(curve);
    let (k, pw) = boehm_insert_repeated(curve.degree, curve.knots.clone(), pw, u_s, multiplicity);
    from_homogeneous(curve.degree, k, &pw, curve.weights.is_some())
}

fn validate_knot_multiplicity(curve: &NurbsCurve3D, u: f64, mult: usize) -> Result<f64, String> {
    let u_snapped = validate_interior_knot(curve, u, "knot")?;
    let existing = count_knot_multiplicity(&curve.knots, u_snapped);
    if existing + mult > curve.degree {
        return Err(format!(
            "inserting knot {u_snapped} {mult} time(s) exceeds degree {} (existing multiplicity {existing})",
            curve.degree
        ));
    }
    Ok(u_snapped)
}

fn validate_interior_knot(curve: &NurbsCurve3D, u: f64, label: &str) -> Result<f64, String> {
    let (t_min, t_max) = curve.domain();
    if u <= t_min + KNOT_EPS || u >= t_max - KNOT_EPS {
        return Err(format!(
            "{label} parameter {u} must lie strictly inside domain ({t_min}, {t_max})"
        ));
    }
    Ok(snap_to_existing_knot(&curve.knots, u))
}

fn boehm_insert_repeated(
    p: usize,
    mut knots: Vec<f64>,
    mut pw: Vec<[f64; 4]>,
    u: f64,
    count: usize,
) -> (Vec<f64>, Vec<[f64; 4]>) {
    for _ in 0..count {
        (knots, pw) = boehm_insert_once(p, &knots, &pw, u);
    }
    (knots, pw)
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
    let u_s = validate_interior_knot(curve, u, "detach")?;
    let refined = refine_for_detach(curve, u_s)?;
    let k = refined
        .knots
        .iter()
        .rposition(|&kv| (kv - u_s).abs() <= KNOT_EPS)
        .ok_or_else(|| format!("internal error: inserted knot {u_s} not found"))?;
    split_refined_curve(&refined, k, u_s)
}

fn refine_for_detach(curve: &NurbsCurve3D, u_s: f64) -> Result<NurbsCurve3D, String> {
    let need = curve
        .degree
        .saturating_sub(count_knot_multiplicity(&curve.knots, u_s));
    if need > 0 {
        insert_curve_knot(curve, u_s, need)
    } else {
        Ok(curve.clone())
    }
}

fn split_refined_curve(
    refined: &NurbsCurve3D,
    k: usize,
    u: f64,
) -> Result<(NurbsCurve3D, NurbsCurve3D), String> {
    let p = refined.degree;
    let split = k - p;
    let mut lk = refined.knots[..=k].to_vec();
    lk.push(u);
    let mut rk = vec![u];
    rk.extend_from_slice(&refined.knots[(split + 1)..]);
    let lw = refined.weights.as_ref().map(|ws| ws[..=split].to_vec());
    let rw = refined.weights.as_ref().map(|ws| ws[split..].to_vec());
    let left = NurbsCurve3D::from_explicit(p, refined.control_points[..=split].to_vec(), lw, lk)?;
    let right = NurbsCurve3D::from_explicit(p, refined.control_points[split..].to_vec(), rw, rk)?;
    Ok((left, right))
}

/// Elevate `curve` to `target_degree` (`curve.degree..=9`) via exact Bezier decomposition.
/// Preserves exact geometry (`< 1e-11`) for both rational and non-rational NURBS curves.
/// Example: `let quintic = elevate_curve_degree(&cubic, 5)?;`.
pub fn elevate_curve_degree(
    curve: &NurbsCurve3D,
    target_degree: usize,
) -> Result<NurbsCurve3D, String> {
    validate_elevation_degree(curve.degree, target_degree)?;
    if target_degree == curve.degree {
        return Ok(curve.clone());
    }
    let (unique, mults) = compress_knots(&curve.knots);
    let pw = decompose_to_bezier_4d(curve, &unique, &mults);
    let delta = target_degree - curve.degree;
    let elev_pw = elevate_bezier_segments(&pw, curve.degree, delta, unique.len() - 1);
    let knots = build_clamped_segment_knots(&unique, target_degree);
    from_homogeneous(target_degree, knots, &elev_pw, curve.weights.is_some())
}

fn validate_elevation_degree(current: usize, target: usize) -> Result<(), String> {
    validate_degree(target)?;
    if target < current {
        return Err(format!(
            "target degree {target} must be >= current degree {current}"
        ));
    }
    Ok(())
}

fn validate_degree(degree: usize) -> Result<(), String> {
    if !(MIN_DEGREE..=MAX_DEGREE).contains(&degree) {
        return Err(format!(
            "target degree {degree} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
        ));
    }
    Ok(())
}

fn decompose_to_bezier_4d(curve: &NurbsCurve3D, unique: &[f64], mults: &[usize]) -> Vec<[f64; 4]> {
    let p = curve.degree;
    let (mut knots, mut pw) = (curve.knots.clone(), to_homogeneous(curve));
    for (&uk, &m) in unique.iter().zip(mults).skip(1).take(unique.len() - 2) {
        (knots, pw) = boehm_insert_repeated(p, knots, pw, uk, p.saturating_sub(m));
    }
    pw
}

fn elevate_bezier_segments(
    cur_pw: &[[f64; 4]],
    p: usize,
    delta: usize,
    segs: usize,
) -> Vec<[f64; 4]> {
    let mut out = Vec::with_capacity(segs * (p + delta) + 1);
    for seg in 0..segs {
        let elev = elevate_bezier_4d(&cur_pw[seg * p..=seg * p + p], p, delta);
        out.extend_from_slice(if seg == 0 { &elev } else { &elev[1..] });
    }
    out
}

fn build_clamped_segment_knots(unique: &[f64], target_degree: usize) -> Vec<f64> {
    let mut knots = Vec::new();
    for (idx, &uk) in unique.iter().enumerate() {
        let mult = if idx == 0 || idx == unique.len() - 1 {
            target_degree + 1
        } else {
            target_degree
        };
        knots.extend(std::iter::repeat_n(uk, mult));
    }
    knots
}

/// Rebuild `curve` with `target_degree` and `target_spans` via uniform arc-length resampling
/// and global B-spline interpolation on an averaged `[0, 1]` knot vector.
/// Example: `let res = rebuild_curve(&curve, 3, 6)?;`.
pub fn rebuild_curve(
    curve: &NurbsCurve3D,
    deg: usize,
    spans: usize,
) -> Result<CurveRebuildResult, String> {
    validate_spans(spans)?;
    fitted_curve(curve, deg, spans)
}

/// The same as [`rebuild_curve`], without its limit for the number of spans.
/// Example: `let fit = fitted_curve(&circle, 6, 80)?;`.
pub(crate) fn fitted_curve(
    curve: &NurbsCurve3D,
    deg: usize,
    spans: usize,
) -> Result<CurveRebuildResult, String> {
    validate_degree(deg)?;
    let params = uniform_fractions(deg + spans);
    let knots = averaged_knots(&params, deg);
    let pts = sample_curve_at_arc_fractions(curve, &params);
    let cvs = solve_linear_system_3d(collocation_matrix(&params, deg, &knots), pts)?;
    let rebuilt = NurbsCurve3D::from_explicit(deg, cvs, None, knots)?;
    let max_deviation = measure_rebuild_deviation(curve, &rebuilt, spans);
    Ok(CurveRebuildResult {
        curve: rebuilt,
        max_deviation,
    })
}

fn validate_spans(spans: usize) -> Result<(), String> {
    if !(MIN_SPANS..=MAX_SPANS).contains(&spans) {
        return Err(format!(
            "span count ({spans}) must be between {MIN_SPANS} and {MAX_SPANS}"
        ));
    }
    Ok(())
}

fn uniform_fractions(count: usize) -> Vec<f64> {
    (0..count).map(|i| i as f64 / (count - 1) as f64).collect()
}

fn measure_rebuild_deviation(orig: &NurbsCurve3D, rebuilt: &NurbsCurve3D, spans: usize) -> f64 {
    let fracs = uniform_fractions((spans * 16).max(65));
    let ref_params = sample_curve_params_at_arc_fractions(orig, &fracs);
    fracs
        .iter()
        .zip(&ref_params)
        .map(|(&u, &t)| closest_point_distance(orig, rebuilt.eval(u), t))
        .fold(0.0_f64, f64::max)
}

/// Offset a planar `curve` by `distance` (cm) in the plane perpendicular to `plane_normal`.
/// Positive distance shifts along `normalize(plane_normal x T(t))` (left normal in CCW XY).
/// Example: `let off = offset_curve_planar(&curve, [0., 0., 1.], 1.5)?;`.
pub fn offset_curve_planar(
    curve: &NurbsCurve3D,
    plane_normal: [f64; 3],
    distance: f64,
) -> Result<NurbsCurve3D, String> {
    let n_hat = validate_offset_inputs(plane_normal, distance)?;
    if distance.abs() <= GEOM_EPS {
        return Ok(curve.clone());
    }
    let (is_line, out_deg, count) = offset_sampling_plan(curve);
    let pts = sample_offset_points(curve, n_hat, distance, count)?;
    if is_line {
        NurbsCurve3D::from_cvs(1, pts, None)
    } else {
        NurbsCurve3D::interpolate_edit_points(out_deg, &pts)
    }
}

fn offset_sampling_plan(curve: &NurbsCurve3D) -> (bool, usize, usize) {
    let is_line = curve.degree == 1 && curve.control_points.len() == 2;
    let out_deg = if is_line {
        1
    } else {
        curve.degree.clamp(MIN_DEGREE, 3)
    };
    let count = if is_line {
        2
    } else {
        (curve.control_points.len() * 4).clamp(out_deg + 1, 65)
    };
    (is_line, out_deg, count)
}

fn validate_offset_inputs(plane_normal: [f64; 3], distance: f64) -> Result<[f64; 3], String> {
    if !distance.is_finite() {
        return Err(format!("offset distance {distance} must be finite"));
    }
    if plane_normal.iter().any(|c| !c.is_finite()) {
        return Err(format!(
            "plane_normal {plane_normal:?} must have finite coordinates"
        ));
    }
    vec3::normalize(plane_normal, GEOM_EPS)
        .ok_or_else(|| format!("plane_normal {plane_normal:?} must be non-zero"))
}

fn sample_offset_points(
    curve: &NurbsCurve3D,
    n_hat: [f64; 3],
    distance: f64,
    count: usize,
) -> Result<Vec<[f64; 3]>, String> {
    let (t0, t1) = curve.domain();
    (0..count)
        .map(|i| {
            let t = t0 + (i as f64 / (count - 1) as f64) * (t1 - t0);
            let tan = curve
                .unit_tangent(t)
                .ok_or_else(|| format!("degenerate tangent at parameter {t}"))?;
            let dir = vec3::normalize(vec3::cross(n_hat, tan), GEOM_EPS).ok_or_else(|| {
                format!("curve tangent at parameter {t} is parallel to plane_normal")
            })?;
            Ok(vec3::add(curve.eval(t), vec3::scale(dir, distance)))
        })
        .collect()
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
    validate_fair_inputs(smoothing_factor, iterations)?;
    let lock = if lock_end_tangents { 2 } else { 1 };
    if curve.control_points.len() <= 2 * lock {
        return Ok(curve.clone());
    }
    let cur = relax_curve_cvs(&curve.control_points, lock, smoothing_factor, iterations);
    NurbsCurve3D::from_explicit(
        curve.degree,
        cur,
        curve.weights.clone(),
        curve.knots.clone(),
    )
}

fn relax_curve_cvs(cvs: &[[f64; 3]], lock: usize, factor: f64, iters: usize) -> Vec<[f64; 3]> {
    let mut cur = cvs.to_vec();
    for _ in 0..iters {
        let prev = cur.clone();
        for i in lock..(cur.len() - lock) {
            let avg = vec3::scale(vec3::add(prev[i - 1], prev[i + 1]), 0.5);
            cur[i] = vec3::lerp(prev[i], avg, factor);
        }
    }
    cur
}

fn validate_fair_inputs(smoothing_factor: f64, iterations: usize) -> Result<(), String> {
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
    Ok(())
}

pub(crate) use crate::surfacing::curves_math::greville_abscissae;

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
