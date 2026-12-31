// SPDX-License-Identifier: GPL-2.0-only
//! Validation and parameterization helpers for 3D NURBS curves.

use crate::vec3;

pub(crate) const MIN_DEGREE: usize = 1;
/// The largest degree of a curve and of a surface; the contract has the same limit (#4405).
pub(crate) const MAX_DEGREE: usize = 9;
pub(super) const MIN_WEIGHT: f64 = 1e-12;
pub(super) const GEOM_EPS: f64 = 1e-12;

pub(super) fn centripetal_parameters(points: &[[f64; 3]]) -> Result<Vec<f64>, String> {
    validate_finite_points(points, "edit point")?;
    let (chords, total) = centripetal_chords(points)?;
    let mut params = Vec::with_capacity(points.len());
    params.push(0.0);
    let mut acc = 0.0;
    for c in &chords[..chords.len() - 1] {
        acc += *c;
        params.push(acc / total);
    }
    params.push(1.0);
    Ok(params)
}

fn centripetal_chords(points: &[[f64; 3]]) -> Result<(Vec<f64>, f64), String> {
    let mut chords = Vec::with_capacity(points.len() - 1);
    let mut total = 0.0;
    for (idx, pair) in points.windows(2).enumerate() {
        let d = vec3::dist(pair[0], pair[1]);
        if d <= GEOM_EPS {
            return Err(format!(
                "consecutive edit points {idx} and {} coincide (distance {d})",
                idx + 1
            ));
        }
        let c = d.sqrt();
        chords.push(c);
        total += c;
    }
    Ok((chords, total))
}

pub(super) fn validate_degree_and_poles(
    degree: usize,
    cvs: &[[f64; 3]],
    weights: Option<&[f64]>,
) -> Result<(), String> {
    if !(MIN_DEGREE..=MAX_DEGREE).contains(&degree) {
        return Err(format!(
            "NURBS curve degree {degree} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
        ));
    }
    if cvs.len() < degree + 1 {
        let need = degree + 1;
        let got = cvs.len();
        return Err(format!(
            "NURBS curve of degree {degree} requires at least {need} control points, got {got}"
        ));
    }
    validate_finite_points(cvs, "control point")?;
    weights.map_or(Ok(()), |w| validate_weights(w, cvs.len()))
}

fn validate_finite_points(points: &[[f64; 3]], label: &str) -> Result<(), String> {
    if let Some((idx, p)) = points
        .iter()
        .enumerate()
        .find(|(_, p)| p.iter().any(|c| !c.is_finite()))
    {
        return Err(format!("{label} {idx} has non-finite coordinates {p:?}"));
    }
    Ok(())
}

fn validate_weights(weights: &[f64], expected: usize) -> Result<(), String> {
    if weights.len() != expected {
        return Err(format!(
            "weights length {} does not match control point count {expected}",
            weights.len()
        ));
    }
    if let Some((idx, &val)) = weights
        .iter()
        .enumerate()
        .find(|(_, v)| !v.is_finite() || **v < MIN_WEIGHT)
    {
        return Err(format!(
            "weight {idx} ({val}) must be finite and >= {MIN_WEIGHT}"
        ));
    }
    Ok(())
}

pub(super) fn validate_knots(knots: &[f64], num_poles: usize, degree: usize) -> Result<(), String> {
    let expected = num_poles + degree + 1;
    if knots.len() != expected {
        return Err(format!(
            "expected {expected} knots (poles + degree + 1), got {}",
            knots.len()
        ));
    }
    if knots.iter().any(|k| !k.is_finite()) {
        return Err("knot vector contains non-finite value".into());
    }
    validate_knot_monotonicity(knots)?;
    if knots[num_poles] <= knots[degree] + GEOM_EPS {
        return Err(format!(
            "knot domain [{}, {}] is degenerate",
            knots[degree], knots[num_poles]
        ));
    }
    Ok(())
}

fn validate_knot_monotonicity(knots: &[f64]) -> Result<(), String> {
    for pair in knots.windows(2) {
        if pair[1] < pair[0] - GEOM_EPS {
            return Err(format!(
                "knot vector must be non-decreasing ({} followed by {})",
                pair[0], pair[1]
            ));
        }
    }
    Ok(())
}
