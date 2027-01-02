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

/// The parameters of `curve` where `cutter` crosses it, in rising order. Two curves that lie on each
/// other for a part of their length cross at the two ends of that part.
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
    without_inner_places(curve, cutter, &found)
}

/// Only the first and the last place of each part where the two curves lie on each other.
fn without_inner_places(curve: &NurbsCurve3D, cutter: &NurbsCurve3D, found: &[f64]) -> Vec<f64> {
    let touches = |a: f64, b: f64| refine_foot(curve, cutter, 0.5 * (a + b)) <= CROSSING_TOL;
    let together: Vec<bool> = found
        .array_windows()
        .map(|[a, b]| touches(*a, *b))
        .collect();
    let joins = |gap: Option<usize>| gap.and_then(|it| together.get(it)).is_some_and(|it| *it);
    let places = found.iter().enumerate();
    let ends = places.filter(|(i, _)| !(joins(i.checked_sub(1)) && joins(Some(*i))));
    ends.map(|(_, u)| *u).collect()
}

/// The distance from the place of `curve` at `u` to `cutter`.
fn refine_foot(curve: &NurbsCurve3D, cutter: &NurbsCurve3D, u: f64) -> f64 {
    let at = curve.eval(u);
    let (_, mut v, _) = nearest_place(&evenly(cutter), u, at);
    for _ in 0..MAX_STEPS {
        let along = cutter.d1(v);
        let length = vec3::dot(along, along).max(GEOM_EPS * GEOM_EPS);
        v = clamped(
            cutter,
            v - vec3::dot(vec3::sub(cutter.eval(v), at), along) / length,
        );
    }
    vec3::dist(cutter.eval(v), at)
}

/// The parameters where `curve` comes back to a place where it was before; each crossing has two.
pub(super) fn self_crossings(curve: &NurbsCurve3D) -> Vec<f64> {
    let places = evenly(curve);
    let parts: Vec<Part> = places.array_windows().map(Part::between).collect();
    let (start, end) = curve.domain();
    let least = 1.5 * (end - start) / SPANS as f64;
    let is_loop = |(u, v): &(f64, f64)| {
        let apart = (u - v).abs();
        apart > least && end - start - apart > least
    };
    let pairs = parts.iter().enumerate().flat_map(|(i, part)| {
        let later = parts.iter().skip(i + 2);
        later
            .filter(|other| part.can_meet(other))
            .map(|other| (part.at, other.at))
    });
    let met = pairs.filter_map(|seed| refine_both(curve, curve, seed));
    met.filter(is_loop).flat_map(|(u, v)| [u, v]).collect()
}

/// The middle of a short part of a curve, and its parameter.
struct Part {
    at: f64,
    middle: [f64; 3],
    length: f64,
}

impl Part {
    fn between([(from, start), (to, end)]: &[(f64, [f64; 3]); 2]) -> Self {
        Self {
            at: 0.5 * (from + to),
            middle: vec3::lerp(*start, *end, 0.5),
            length: vec3::dist(*start, *end),
        }
    }

    fn can_meet(&self, other: &Self) -> bool {
        vec3::dist(self.middle, other.middle) <= 0.5 * (self.length + other.length)
    }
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
    refine_both(curve, cutter, seed).map(|(u, _)| u)
}

/// As [`refine`], with the parameters of both curves.
fn refine_both(
    curve: &NurbsCurve3D,
    cutter: &NurbsCurve3D,
    (mut u, mut v): (f64, f64),
) -> Option<(f64, f64)> {
    for _ in 0..MAX_STEPS {
        let gap = vec3::sub(curve.eval(u), cutter.eval(v));
        let Some((step_u, step_v)) = step_to_meet(curve.d1(u), cutter.d1(v), gap) else {
            break;
        };
        u = clamped(curve, u + step_u);
        v = clamped(cutter, v + step_v);
    }
    (vec3::dist(curve.eval(u), cutter.eval(v)) <= CROSSING_TOL).then_some((u, v))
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
