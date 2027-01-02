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
    let (first, second) = orient_joining_curves(curve_a, curve_b, tol)?;
    let p = first.degree.max(second.degree);
    let a = elevate_curve_degree(&first, p)?;
    let b = elevate_curve_degree(&second, p)?;
    let poles = merge_join_poles(&a, &b)?;
    let (weights, knots) = (merge_join_weights(&a, &b), merge_join_knots(&a, &b, p));
    NurbsCurve3D::from_explicit(p, poles, weights, knots)
}

fn orient_joining_curves(
    a: &NurbsCurve3D,
    b: &NurbsCurve3D,
    tol: f64,
) -> Result<(NurbsCurve3D, NurbsCurve3D), String> {
    let gaps = endpoint_gaps(a, b);
    match gaps.iter().position(|&g| g <= tol) {
        Some(0) => Ok((a.clone(), b.clone())),
        Some(1) => Ok((a.clone(), reverse_curve(b))),
        Some(2) => Ok((b.clone(), a.clone())),
        Some(3) => Ok((reverse_curve(a), b.clone())),
        _ => {
            let min_gap = gaps.into_iter().fold(f64::INFINITY, f64::min);
            Err(format!(
                "curves do not meet within tolerance {tol:.3e} (min endpoint gap {min_gap:.3e})"
            ))
        }
    }
}

fn endpoint_gaps(a: &NurbsCurve3D, b: &NurbsCurve3D) -> [f64; 4] {
    let ((ta0, ta1), (tb0, tb1)) = (a.domain(), b.domain());
    let (a0, a1, b0, b1) = (a.eval(ta0), a.eval(ta1), b.eval(tb0), b.eval(tb1));
    [
        vec3::dist(a1, b0),
        vec3::dist(a1, b1),
        vec3::dist(a0, b1),
        vec3::dist(a0, b0),
    ]
}

fn merge_join_poles(a: &NurbsCurve3D, b: &NurbsCurve3D) -> Result<Vec<[f64; 3]>, String> {
    let mut poles = a.control_points.clone();
    let Some(last) = poles.last_mut() else {
        return Err("empty curve_a".to_string());
    };
    let Some(&first_b) = b.control_points.first() else {
        return Err("empty curve_b".to_string());
    };
    *last = vec3::lerp(*last, first_b, 0.5);
    poles.extend_from_slice(&b.control_points[1..]);
    Ok(poles)
}

fn merge_join_weights(a: &NurbsCurve3D, b: &NurbsCurve3D) -> Option<Vec<f64>> {
    if a.weights.is_none() && b.weights.is_none() {
        return None;
    }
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
}

fn merge_join_knots(a: &NurbsCurve3D, b: &NurbsCurve3D, p: usize) -> Vec<f64> {
    let len_a = a.arc_length(16).max(GEOM_EPS);
    let len_b = b.arc_length(16).max(GEOM_EPS);
    let split = (len_a / (len_a + len_b)).clamp(0.05, 0.95);
    let a_knots = remap_knots(&a.knots, 0.0, split);
    let b_knots = remap_knots(&b.knots, split, 1.0);
    let mut knots = Vec::with_capacity(a_knots.len() + b_knots.len() - p - 2);
    knots.extend_from_slice(&a_knots[..a_knots.len() - 1]);
    knots.extend_from_slice(&b_knots[p + 1..]);
    knots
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
