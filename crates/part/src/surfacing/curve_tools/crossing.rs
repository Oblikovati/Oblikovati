// SPDX-License-Identifier: GPL-2.0-only
//! Trim a curve at the place where a second curve crosses it (#4405).
use super::math::{GEOM_EPS, solve_2x2};
use crate::{
    surfacing::{align_rebuild::detach_curve_at, curves::NurbsCurve3D},
    vec3,
};

/// Spans of each curve in the search for the crossings.
const SPANS: usize = 128;
const MAX_STEPS: usize = 24;
/// Two curves cross when they are this near, in cm; the same limit as for a curve fillet.
const CROSSING_TOL: f64 = 1e-4; // tol:sew

/// The part of `curve` from its start to the first crossing with `cutter`, or, with `keep_end`,
/// from the last crossing to its end. The part keeps its parameters.
///
/// # Example
/// ```ignore
/// let left = trim_curve_at_crossing(&curve, &cutter, false)?;
/// ```
pub fn trim_curve_at_crossing(
    curve: &NurbsCurve3D,
    cutter: &NurbsCurve3D,
    keep_end: bool,
) -> Result<NurbsCurve3D, String> {
    let (start, end) = curve.domain();
    let edge = (end - start) * GEOM_EPS.sqrt();
    let mut inside = crossings(curve, cutter);
    inside.retain(|u| *u > start + edge && *u < end - edge);
    let at = if keep_end {
        inside.last()
    } else {
        inside.first()
    };
    let Some(at) = at else {
        return Err("the cutting curve does not cross the curve between its ends".into());
    };
    let (before, after) = detach_curve_at(curve, *at)?;
    Ok(if keep_end { after } else { before })
}

/// The parameters of `curve` where `cutter` crosses it, in rising order.
pub(super) fn crossings(curve: &NurbsCurve3D, cutter: &NurbsCurve3D) -> Vec<f64> {
    let places = evenly(cutter);
    let nearest: Vec<_> = evenly(curve)
        .into_iter()
        .map(|(u, at)| nearest_place(&places, u, at))
        .collect();
    let seeds = (0..nearest.len()).filter(|&i| is_lowest(&nearest, i));
    let mut found: Vec<f64> = seeds
        .filter_map(|i| refine(curve, cutter, (nearest[i].0, nearest[i].1)))
        .collect();
    found.sort_by(f64::total_cmp);
    let (start, end) = curve.domain();
    found.dedup_by(|b, a| *b - *a <= (end - start) * GEOM_EPS.sqrt());
    found
}

fn evenly(curve: &NurbsCurve3D) -> Vec<(f64, [f64; 3])> {
    let (start, end) = curve.domain();
    let at = |i: usize| start + (end - start) * i as f64 / SPANS as f64;
    (0..=SPANS).map(|i| (at(i), curve.eval(at(i)))).collect()
}

/// The parameters of both curves and the distance from `at` to the polyline of the cutter.
fn nearest_place(places: &[(f64, [f64; 3])], u: f64, at: [f64; 3]) -> (f64, f64, f64) {
    let spans = places.windows(2).map(|pair| {
        let along = vec3::sub(pair[1].1, pair[0].1);
        let length = vec3::dot(along, along).max(GEOM_EPS * GEOM_EPS);
        let r = (vec3::dot(vec3::sub(at, pair[0].1), along) / length).clamp(0.0, 1.0);
        let foot = vec3::add(pair[0].1, vec3::scale(along, r));
        (
            pair[0].0 + r * (pair[1].0 - pair[0].0),
            vec3::dist(at, foot),
        )
    });
    let (v, gap) = spans
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((0.0, f64::INFINITY));
    (u, v, gap)
}

fn is_lowest(nearest: &[(f64, f64, f64)], i: usize) -> bool {
    let gap = |i: usize| nearest.get(i).map_or(f64::INFINITY, |place| place.2);
    gap(i) <= gap(i + 1) && i.checked_sub(1).is_none_or(|before| gap(i) <= gap(before))
}

/// Gauss-Newton steps to the smallest distance; `None` when the curves do not meet there.
fn refine(curve: &NurbsCurve3D, cutter: &NurbsCurve3D, seed: (f64, f64)) -> Option<f64> {
    let (mut u, mut v) = seed;
    for _ in 0..MAX_STEPS {
        let gap = vec3::sub(curve.eval(u), cutter.eval(v));
        let Some((step_u, step_v)) = step_to_meet(curve.d1(u), cutter.d1(v), gap) else {
            break;
        };
        u = clamped(curve, u + step_u);
        v = clamped(cutter, v + step_v);
    }
    (vec3::dist(curve.eval(u), cutter.eval(v)) <= CROSSING_TOL).then_some(u)
}

/// The parameter steps that make `gap` smallest when both curves go straight on.
fn step_to_meet(du: [f64; 3], cutter_dv: [f64; 3], gap: [f64; 3]) -> Option<(f64, f64)> {
    let dv = vec3::scale(cutter_dv, -1.0);
    let cross = vec3::dot(du, dv);
    let (right_u, right_v) = (-vec3::dot(du, gap), -vec3::dot(dv, gap));
    let (uu, vv) = (vec3::dot(du, du), vec3::dot(dv, dv));
    solve_2x2(uu, cross, cross, vv, right_u, right_v)
}

fn clamped(curve: &NurbsCurve3D, at: f64) -> f64 {
    let (start, end) = curve.domain();
    at.clamp(start, end)
}
