// SPDX-License-Identifier: GPL-2.0-only
//! Keypoint toolbox parity primitives: rectangle, line tangent to circle, tangent arc,
//! and curve break/join (Milestone M49 Step 6B-2, #4250, #4261).

use super::edit::reverse_curve;
use super::math::{GEOM_EPS, PLANE_TOL, build_rational_arc, validate_point};
use crate::surfacing::align_rebuild::{detach_curve_at, elevate_curve_degree};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::keypoint_curves::keypoint_line;
use crate::vec3;
use std::f64::consts::TAU;

/// Construct a closed rectangle of four exact degree-1 NURBS keypoint edges starting at `origin`
/// along `u_axis` (length `width`) and orthogonalized `v_axis` (length `height`).
/// Example: `let edges = keypoint_rectangle([0.; 3], [1.,0.,0.], [0.,1.,0.], 10.0, 5.0)?;`.
pub fn keypoint_rectangle(
    origin: [f64; 3],
    u_axis: [f64; 3],
    v_axis: [f64; 3],
    width: f64,
    height: f64,
) -> Result<[NurbsCurve3D; 4], String> {
    validate_point(origin, "origin")?;
    validate_point(u_axis, "u_axis")?;
    validate_point(v_axis, "v_axis")?;
    if !width.is_finite() || width <= GEOM_EPS {
        return Err(format!(
            "rectangle width {width} must be finite and positive"
        ));
    }
    if !height.is_finite() || height <= GEOM_EPS {
        return Err(format!(
            "rectangle height {height} must be finite and positive"
        ));
    }
    let u_hat =
        vec3::normalize(u_axis, GEOM_EPS).ok_or_else(|| "u_axis must be non-zero".to_string())?;
    let v_perp = vec3::sub(v_axis, vec3::scale(u_hat, vec3::dot(v_axis, u_hat)));
    let v_hat = vec3::normalize(v_perp, GEOM_EPS)
        .ok_or_else(|| "v_axis must not be collinear with u_axis".to_string())?;

    let p0 = origin;
    let p1 = vec3::add(p0, vec3::scale(u_hat, width));
    let p2 = vec3::add(p1, vec3::scale(v_hat, height));
    let p3 = vec3::add(p0, vec3::scale(v_hat, height));

    Ok([
        keypoint_line(p0, p1)?,
        keypoint_line(p1, p2)?,
        keypoint_line(p2, p3)?,
        keypoint_line(p3, p0)?,
    ])
}

/// Construct an exact degree-1 NURBS line from `point_outside` tangent to the circle defined by
/// `(circle_center, circle_normal, radius)`. `side_sign` (`>= 0` vs `< 0`) selects which of the
/// two tangent points around `circle_normal` is used.
/// Example: `let tan = keypoint_line_tangent_to_circle([10.,0.,0.], [0.;3], [0.,0.,1.], 4.0, 1.0)?;`.
pub fn keypoint_line_tangent_to_circle(
    point_outside: [f64; 3],
    circle_center: [f64; 3],
    circle_normal: [f64; 3],
    radius: f64,
    side_sign: f64,
) -> Result<NurbsCurve3D, String> {
    validate_point(point_outside, "point_outside")?;
    validate_point(circle_center, "circle_center")?;
    validate_point(circle_normal, "circle_normal")?;
    if !radius.is_finite() || radius <= GEOM_EPS {
        return Err(format!(
            "circle radius {radius} must be finite and positive"
        ));
    }
    if !side_sign.is_finite() {
        return Err("side_sign must be finite".into());
    }
    let n_hat = vec3::normalize(circle_normal, GEOM_EPS)
        .ok_or_else(|| "circle_normal must be non-zero".to_string())?;
    let rel = vec3::sub(point_outside, circle_center);
    let oop = vec3::dot(rel, n_hat).abs();
    if oop > PLANE_TOL {
        return Err(format!(
            "point_outside is not coplanar with circle (distance {oop:.3e})"
        ));
    }
    let planar = vec3::sub(rel, vec3::scale(n_hat, vec3::dot(rel, n_hat)));
    let dist = vec3::norm(planar);
    if dist <= radius + GEOM_EPS {
        return Err(format!(
            "point_outside distance {dist} must be strictly greater than radius {radius}"
        ));
    }
    let e_r = vec3::scale(planar, 1.0 / dist);
    let e_t = vec3::cross(n_hat, e_r);
    let cos_a = radius / dist;
    let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();
    let sign = if side_sign >= 0.0 { 1.0 } else { -1.0 };
    let tangent_pt = vec3::add(
        circle_center,
        vec3::add(
            vec3::scale(e_r, radius * cos_a),
            vec3::scale(e_t, sign * radius * sin_a),
        ),
    );
    keypoint_line(point_outside, tangent_pt)
}

/// Construct an exact rational quadratic circular arc starting at `start_point`, tangent to
/// `start_tangent`, and ending at `end_point`.
/// Example: `let arc = keypoint_arc_tangent([0.,0.,0.], [1.,0.,0.], [5.,5.,0.])?;`.
pub fn keypoint_arc_tangent(
    start_point: [f64; 3],
    start_tangent: [f64; 3],
    end_point: [f64; 3],
) -> Result<NurbsCurve3D, String> {
    validate_point(start_point, "start_point")?;
    validate_point(start_tangent, "start_tangent")?;
    validate_point(end_point, "end_point")?;

    let t_hat = vec3::normalize(start_tangent, GEOM_EPS)
        .ok_or_else(|| "start_tangent must be non-zero".to_string())?;
    let chord = vec3::sub(end_point, start_point);
    let chord_len_sq = vec3::norm_sq(chord);
    if chord_len_sq <= GEOM_EPS * GEOM_EPS {
        return Err("start_point and end_point coincide".into());
    }
    let n_raw = vec3::cross(t_hat, chord);
    let n_hat = vec3::normalize(n_raw, GEOM_EPS)
        .ok_or_else(|| "end_point lies on the start_tangent line (collinear)".to_string())?;
    let inward = vec3::cross(n_hat, t_hat);
    let c_n = vec3::dot(chord, inward);
    if c_n <= GEOM_EPS {
        return Err("degenerate tangent arc geometry".into());
    }
    let radius = chord_len_sq / (2.0 * c_n);
    let center = vec3::add(start_point, vec3::scale(inward, radius));
    let u_hat = vec3::scale(inward, -1.0);
    let v_hat = t_hat;

    let d1 = vec3::sub(end_point, center);
    let mut sweep = vec3::dot(d1, v_hat).atan2(vec3::dot(d1, u_hat));
    if sweep <= GEOM_EPS {
        sweep += TAU;
    }
    build_rational_arc(center, u_hat, v_hat, radius, sweep)
}

/// Break `curve` cleanly at parameter `u` into two exact sub-curves `(left, right)`.
/// Example: `let (left, right) = keypoint_break_curve(&curve, 0.5)?;`.
pub fn keypoint_break_curve(
    curve: &NurbsCurve3D,
    u: f64,
) -> Result<(NurbsCurve3D, NurbsCurve3D), String> {
    detach_curve_at(curve, u)
}

/// Join two endpoint-meeting NURBS curves into a single valid multi-span `NurbsCurve3D`
/// (automatically elevating degree, harmonizing rationality/weights, and orienting endpoints
/// within `tol`).
/// Example: `let joined = keypoint_join_curves(&curve_a, &curve_b, 1e-4)?;`.
pub fn keypoint_join_curves(
    curve_a: &NurbsCurve3D,
    curve_b: &NurbsCurve3D,
    tol: f64,
) -> Result<NurbsCurve3D, String> {
    if !tol.is_finite() || tol < 0.0 {
        return Err(format!(
            "join tolerance {tol} must be finite and non-negative"
        ));
    }
    let (ta0, ta1) = curve_a.domain();
    let (tb0, tb1) = curve_b.domain();
    let a_start = curve_a.eval(ta0);
    let a_end = curve_a.eval(ta1);
    let b_start = curve_b.eval(tb0);
    let b_end = curve_b.eval(tb1);

    let (first, second) = if vec3::dist(a_end, b_start) <= tol {
        (curve_a.clone(), curve_b.clone())
    } else if vec3::dist(a_end, b_end) <= tol {
        (curve_a.clone(), reverse_curve(curve_b))
    } else if vec3::dist(a_start, b_end) <= tol {
        (curve_b.clone(), curve_a.clone())
    } else if vec3::dist(a_start, b_start) <= tol {
        (reverse_curve(curve_a), curve_b.clone())
    } else {
        let min_gap = [
            vec3::dist(a_end, b_start),
            vec3::dist(a_end, b_end),
            vec3::dist(a_start, b_end),
            vec3::dist(a_start, b_start),
        ]
        .into_iter()
        .fold(f64::INFINITY, f64::min);
        return Err(format!(
            "curves do not meet within tolerance {tol:.3e} (min endpoint gap {min_gap:.3e})"
        ));
    };

    let p = first.degree.max(second.degree);
    let a = elevate_curve_degree(&first, p)?;
    let b = elevate_curve_degree(&second, p)?;

    let len_a = a.arc_length(16).max(GEOM_EPS);
    let len_b = b.arc_length(16).max(GEOM_EPS);
    let split = (len_a / (len_a + len_b)).clamp(0.05, 0.95);
    let a_knots = remap_knots(&a.knots, 0.0, split);
    let b_knots = remap_knots(&b.knots, split, 1.0);

    let is_rational = a.weights.is_some() || b.weights.is_some();
    let mut poles = a.control_points.clone();
    let mid_pt = vec3::lerp(
        *poles.last().ok_or_else(|| "empty curve_a".to_string())?,
        b.control_points[0],
        0.5,
    );
    if let Some(last) = poles.last_mut() {
        *last = mid_pt;
    }
    poles.extend_from_slice(&b.control_points[1..]);

    let weights = if is_rational {
        let mut wa = a
            .weights
            .clone()
            .unwrap_or_else(|| vec![1.0; a.control_points.len()]);
        let wb = b
            .weights
            .clone()
            .unwrap_or_else(|| vec![1.0; b.control_points.len()]);
        let w_scale = wa.last().copied().unwrap_or(1.0) / wb[0].max(GEOM_EPS);
        wa.extend(wb[1..].iter().map(|&w| w * w_scale));
        Some(wa)
    } else {
        None
    };

    // Concatenate knots so the junction knot `split` has multiplicity `p` (C0 exact join).
    let mut knots = Vec::with_capacity(poles.len() + p + 1);
    knots.extend_from_slice(&a_knots[..a_knots.len() - 1]);
    knots.extend_from_slice(&b_knots[p + 1..]);
    NurbsCurve3D::from_explicit(p, poles, weights, knots)
}

fn remap_knots(knots: &[f64], new_min: f64, new_max: f64) -> Vec<f64> {
    let old_min = knots.first().copied().unwrap_or(0.0);
    let old_max = knots.last().copied().unwrap_or(1.0);
    let span = (old_max - old_min).max(GEOM_EPS);
    knots
        .iter()
        .map(|&k| new_min + (k - old_min) / span * (new_max - new_min))
        .collect()
}
