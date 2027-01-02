// SPDX-License-Identifier: GPL-2.0-only
//! Add points after an end of a curve without a change of the part that is there (#4405).
//!
//! Each new point gives one control point and one simple knot, thus the curve stays as smooth as
//! its degree permits. The last span has a polar form, and its values at the new knots are the
//! control points that keep the old part (Ramshaw 1989, "Blossoms are polar forms").
use super::open_ends;
use crate::{
    surfacing::{
        align_rebuild::{from_homogeneous, to_homogeneous},
        curve_tools::reverse_curve,
        curves::NurbsCurve3D,
    },
    tolerances::CONFUSION_TOL,
    vec3,
};

/// Parts of the curve for the measure of its length.
const LENGTH_PARTS: usize = 32;

/// The curve that goes on through `points` after its end, or before its start.
///
/// # Example
/// `let longer = extend_curve(&curve, &[[4.0, 0.0, 0.0]], false)?;`
pub(crate) fn extend_curve(
    curve: &NurbsCurve3D,
    points: &[[f64; 3]],
    at_start: bool,
) -> Result<NurbsCurve3D, String> {
    open_ends(curve)?;
    if points.is_empty() {
        return Err("got 0 points: expected one point or more after the end of the curve".into());
    }
    let turned = |curve: NurbsCurve3D| match at_start {
        true => reverse_curve(&curve),
        false => curve,
    };
    let longer = points.iter().try_fold(turned(curve.clone()), with_point);
    longer.map(turned)
}

/// The step of the parameter has the mean speed of the curve, thus the new part has it too.
fn with_point(curve: NurbsCurve3D, point: &[f64; 3]) -> Result<NurbsCurve3D, String> {
    let (start, end) = curve.domain();
    let chord = vec3::dist(curve.eval(end), *point);
    if !chord.is_finite() || chord <= CONFUSION_TOL {
        return Err(format!(
            "point {point:?}: expected a place that is not the end of the curve"
        ));
    }
    let reached = end + (end - start) * chord / curve.arc_length(LENGTH_PARTS);
    let (degree, count) = (curve.degree, curve.control_points.len());
    let mut knots = curve.knots[..=count].to_vec();
    knots.extend(std::iter::repeat_n(reached, degree + 1));
    let poles = poles_after(&curve, &knots, *point);
    from_homogeneous(degree, knots, &poles, curve.weights.is_some())
}

/// The weighted control points for the longer `knots`; the last one is at `point`.
fn poles_after(curve: &NurbsCurve3D, knots: &[f64], point: [f64; 3]) -> Vec<[f64; 4]> {
    let (degree, count) = (curve.degree, curve.control_points.len());
    let old = to_homogeneous(curve);
    let mut poles = old.clone();
    for index in count - degree + 1..count {
        let places = &knots[index + 1..=index + degree];
        poles[index] = polar_value(curve, &old, places);
    }
    let weight = poles[count - 1][3];
    let [x, y, z] = vec3::scale(point, weight);
    poles.push([x, y, z, weight]);
    poles
}

/// The polar form of the last span of `curve` at `places`, one for each degree.
fn polar_value(curve: &NurbsCurve3D, poles: &[[f64; 4]], places: &[f64]) -> [f64; 4] {
    let (degree, span) = (curve.degree, poles.len() - 1);
    let mut row = poles[span - degree..].to_vec();
    for (done, place) in places.iter().enumerate() {
        for index in (done + 1..=degree).rev() {
            let from = curve.knots[index + span - degree];
            let to = curve.knots[index + span - done];
            let part = (place - from) / (to - from);
            let (before, after) = (row[index - 1], row[index]);
            row[index] = std::array::from_fn(|i| before[i] + part * (after[i] - before[i]));
        }
    }
    row[degree]
}

#[cfg(test)]
#[path = "extend_tests.rs"]
mod tests;
