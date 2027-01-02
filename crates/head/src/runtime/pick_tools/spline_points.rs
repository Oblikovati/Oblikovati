// SPDX-License-Identifier: GPL-2.0-only
//! The places of a NURBS curve at its knots (#4405).

use super::cv_net::Place;
use oblikovati_api::types::BSplineCurveDef;

/// tol:param - two knots with this part of the full range between them are one knot.
const SAME_KNOT: f64 = 1e-9;

/// The places at the different knots from the start to the end of the curve. A curve with a wrong
/// number of knots has no edit points.
pub(super) fn knot_places(curve: &BSplineCurveDef) -> Vec<Place> {
    let knots = curve.knots.as_deref().unwrap_or_default();
    let poles = weighted_poles(curve);
    let degree = usize::try_from(curve.degree).unwrap_or(0);
    if degree == 0 || poles.len() <= degree || knots.len() != poles.len() + degree + 1 {
        return Vec::new();
    }
    let ends = [knots[degree], knots[poles.len()]];
    let mut used: Vec<f64> = knots[degree..=poles.len()].to_vec();
    used.dedup_by(|a, b| (*a - *b).abs() <= SAME_KNOT * (ends[1] - ends[0]));
    let places = used
        .into_iter()
        .map(|at| place_at(&poles, knots, degree, at));
    places.collect()
}

fn weighted_poles(curve: &BSplineCurveDef) -> Vec<[f64; 4]> {
    let weights = curve.weights.as_deref().unwrap_or_default();
    let poles = curve.poles.iter().flatten().enumerate();
    poles
        .map(|(index, pole)| {
            let weight = weights.get(index).copied().unwrap_or(1.0);
            [pole.x * weight, pole.y * weight, pole.z * weight, weight]
        })
        .collect()
}

/// The algorithm of de Boor.
fn place_at(poles: &[[f64; 4]], knots: &[f64], degree: usize, at: f64) -> Place {
    let spans = degree..poles.len();
    let last = poles.len() - 1;
    let span = spans
        .rev()
        .find(|span| knots[*span] <= at && knots[*span] < knots[span + 1]);
    let span = span.unwrap_or(last);
    let mut near = poles[span - degree..=span].to_vec();
    for level in 1..=degree {
        for index in (level..=degree).rev() {
            let low = knots[index + span - degree];
            let part = (at - low) / (knots[index + 1 + span - level] - low);
            let [before, own] = [near[index - 1], near[index]];
            near[index] = std::array::from_fn(|i| before[i] * (1.0 - part) + own[i] * part);
        }
    }
    let [x, y, z, weight] = near[degree];
    [x / weight, y / weight, z / weight]
}

#[cfg(test)]
#[path = "spline_points_tests.rs"]
mod tests;
