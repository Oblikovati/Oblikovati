// SPDX-License-Identifier: GPL-2.0-only
//! The places where the curvature of a curve changes its direction (#4405).
use super::{
    division::SAME_PLACE_CM,
    math::{GEOM_EPS, best_fit_plane},
};
use crate::{surfacing::curves::NurbsCurve3D, vec3};

/// Samples of each span of the curve.
const PARTS: usize = 64;
/// A run with more flat samples is a straight part, which has no single place to divide.
const LONGEST_FLAT_RUN: usize = 4;
/// A curve is straight below this curvature, in 1/cm: 1e-6 for each mm.
const FLAT: f64 = 1e-5; // tol:curvature
/// The CVs of a planar curve are this near to one plane, in cm: 0.001 mm.
const PLANAR_CM: f64 = 1e-4; // tol:sew
const BISECTIONS: usize = 60;

/// The parameters of the inflections in rising order. A closed curve can have one at its start,
/// which is then the first parameter; an open curve has none at its ends.
///
/// # Example
/// `let places = inflections(&curve);`
pub(crate) fn inflections(curve: &NurbsCurve3D) -> Vec<f64> {
    let samples: Vec<Turn> = parameters(curve).iter().map(|u| turn(curve, *u)).collect();
    let bent: Vec<(usize, &Turn)> = samples.iter().enumerate().filter(|it| !it.1.flat).collect();
    let is_planar = is_planar(curve);
    let pairs = bent.array_windows().filter(|[(i, a), (k, b)]| {
        k - i <= LONGEST_FLAT_RUN + 1 && vec3::dot(a.side, b.side) < 0.0
    });
    let found = pairs.map(|[(_, a), (_, b)]| change_between(curve, a, b));
    // A curve in space turns about its tangent, which is an inflection only without curvature.
    let found = found.filter(|u| is_planar || turn(curve, *u).flat);
    let mut found: Vec<f64> = seam_change(curve, &bent).into_iter().chain(found).collect();
    merge_near(curve, &mut found);
    found
}

/// The direction about which the curve turns at a parameter.
struct Turn {
    at: f64,
    side: [f64; 3],
    flat: bool,
}

fn turn(curve: &NurbsCurve3D, at: f64) -> Turn {
    let along = curve.d1(at);
    let side = vec3::cross(along, curve.d2(at));
    let speed = vec3::norm(along).max(GEOM_EPS);
    let flat = vec3::norm(side) < FLAT * speed.powi(3);
    Turn { at, side, flat }
}

fn parameters(curve: &NurbsCurve3D) -> Vec<f64> {
    let (start, end) = curve.domain();
    let mut knots = curve.knots.clone();
    knots.retain(|knot| (start..=end).contains(knot));
    knots.dedup();
    let spans = knots.array_windows().flat_map(|[from, to]| {
        let step = (to - from) / PARTS as f64;
        (0..PARTS).map(move |part| from + step * part as f64)
    });
    spans.chain([end]).collect()
}

fn is_planar(curve: &NurbsCurve3D) -> bool {
    let plane = best_fit_plane(&curve.control_points);
    plane.is_ok_and(|(origin, normal)| {
        let mut cvs = curve.control_points.iter();
        cvs.all(|cv| vec3::dot(vec3::sub(*cv, origin), normal).abs() <= PLANAR_CM)
    })
}

/// The turn has the side of `a` before the result, and the opposite one after it.
fn change_between(curve: &NurbsCurve3D, a: &Turn, b: &Turn) -> f64 {
    let (mut low, mut high) = (a.at, b.at);
    for _ in 0..BISECTIONS {
        let middle = 0.5 * (low + high);
        match vec3::dot(turn(curve, middle).side, a.side) > 0.0 {
            true => low = middle,
            false => high = middle,
        }
    }
    0.5 * (low + high)
}

/// The start of a closed curve when the turn changes there.
fn seam_change(curve: &NurbsCurve3D, bent: &[(usize, &Turn)]) -> Option<f64> {
    let (start, end) = curve.domain();
    let [(_, first), .., (_, last)] = bent else {
        return None;
    };
    let reach = (end - start) * LONGEST_FLAT_RUN as f64 / PARTS as f64;
    let is_near = first.at - start <= reach && end - last.at <= reach;
    let changes = is_near && vec3::dot(first.side, last.side) < 0.0;
    (changes && curve.meets_itself()).then_some(start)
}

fn merge_near(curve: &NurbsCurve3D, places: &mut Vec<f64>) {
    places.dedup_by(|next, kept| {
        let is_same = vec3::dist(curve.eval(*next), curve.eval(*kept)) < SAME_PLACE_CM;
        if is_same {
            *kept = 0.5 * (*next + *kept);
        }
        is_same
    });
}
