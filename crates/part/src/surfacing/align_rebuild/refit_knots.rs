// SPDX-License-Identifier: GPL-2.0-only
//! The knots of a rebuilt curve, on parameters from 0 to 1 (#4405).
use crate::{surfacing::curves::NurbsCurve3D, vec3};

/// Places that measure how the bend changes along the curve.
const PLACES: usize = 512;
/// A straight part also gets some of the knots.
const STRAIGHT_PART: f64 = 0.1;

/// The knots of `curve` moved to the range from 0 to 1.
pub(super) fn normalized(curve: &NurbsCurve3D) -> Vec<f64> {
    let (start, end) = curve.domain();
    let knots = curve.knots.iter();
    knots
        .map(|knot| ((knot - start) / (end - start)).clamp(0.0, 1.0))
        .collect()
}

/// The complete knots of a curve that starts and ends at its first and last point.
pub(super) fn clamped(degree: usize, inner: &[f64]) -> Vec<f64> {
    let ends = |knot| std::iter::repeat_n(knot, degree + 1);
    ends(0.0)
        .chain(inner.iter().copied())
        .chain(ends(1.0))
        .collect()
}

pub(super) fn even_knots(spans: usize) -> Vec<f64> {
    (1..spans).map(|knot| knot as f64 / spans as f64).collect()
}

/// The knots divide the turn of the tangent into equal parts.
pub(super) fn knots_by_bend(curve: &NurbsCurve3D, spans: usize) -> Vec<f64> {
    let turns = turns(curve);
    let total: f64 = turns.iter().sum();
    let mut reached = 0.0;
    let mut knots = Vec::with_capacity(spans);
    for (step, part) in turns.iter().enumerate() {
        while knots.len() + 1 < spans {
            let wanted = total * (knots.len() + 1) as f64 / spans as f64;
            if reached + part < wanted {
                break;
            }
            knots.push((step as f64 + (wanted - reached) / part) / PLACES as f64);
        }
        reached += part;
    }
    knots
}

/// The turn of the tangent at each place, and for each place the same small value more.
fn turns(curve: &NurbsCurve3D) -> Vec<f64> {
    let (start, end) = curve.domain();
    let turn = |step: usize| {
        let at = start + (step as f64 + 0.5) / PLACES as f64 * (end - start);
        curve.curvature(at) * vec3::norm(curve.d1(at))
    };
    let turns: Vec<f64> = (0..PLACES).map(turn).collect();
    let mean = turns.iter().sum::<f64>() / PLACES as f64;
    // A straight curve has no turn, and it then gets equal spans.
    let even = if mean > 0.0 {
        STRAIGHT_PART * mean
    } else {
        1.0
    };
    turns.into_iter().map(|turn| turn + even).collect()
}
