// SPDX-License-Identifier: GPL-2.0-only
//! Keypoint curve join tool (Milestone M49 Step 6B-2, #4250, #4261).

use super::edit::reverse_curve;
use super::math::GEOM_EPS;
use crate::surfacing::align_rebuild::elevate_curve_degree;
use crate::surfacing::curves::NurbsCurve3D;
use crate::vec3;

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
