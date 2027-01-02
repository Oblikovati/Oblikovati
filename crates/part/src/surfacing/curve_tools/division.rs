// SPDX-License-Identifier: GPL-2.0-only
//! Divide curves at the places where they cross each other or themselves (#4405).
use super::crossing::{crossings, self_crossings};
use crate::{surfacing::curves::NurbsCurve3D, tolerances::CONFUSION_TOL, vec3};

/// Two places of a curve that are nearer are one place, in cm: 0.01 mm.
pub(super) const SAME_PLACE_CM: f64 = 1e-3; // tol:sew

impl NurbsCurve3D {
    /// Whether the curve ends where it starts.
    pub(crate) fn meets_itself(&self) -> bool {
        let (start, end) = self.domain();
        vec3::dist(self.eval(start), self.eval(end)) <= CONFUSION_TOL
    }
}

/// The parameters where `curves[index]` crosses itself or another curve, in rising order. A place
/// at an end of an open curve does not divide it.
///
/// # Example
/// `let places = crossing_places(&curves, 0);`
pub(crate) fn crossing_places(curves: &[NurbsCurve3D], index: usize) -> Vec<f64> {
    let curve = &curves[index];
    let others = curves.iter().enumerate();
    let others = others.filter(|(other, _)| *other != index);
    let others = others.map(|(_, other)| other);
    settled_places(curve, places_between(curve, others, true))
}

/// The parameters where `curve` crosses one of `others`, and where it crosses itself. They have no
/// order, and the ends can be among them.
///
/// # Example
/// `let places = places_between(&curve, &cutters, false);`
pub(super) fn places_between<'a>(
    curve: &NurbsCurve3D,
    others: impl IntoIterator<Item = &'a NurbsCurve3D>,
    with_itself: bool,
) -> Vec<f64> {
    let others = others.into_iter();
    let mut places: Vec<f64> = others.flat_map(|other| crossings(curve, other)).collect();
    if with_itself {
        places.extend(self_crossings(curve));
    }
    places
}

/// The places in rising order, each one time, without the ends of an open curve.
///
/// # Example
/// `let cuts = settled_places(&curve, vec![0.7, 0.2, 0.7]);`
pub(super) fn settled_places(curve: &NurbsCurve3D, mut places: Vec<f64>) -> Vec<f64> {
    settle_ends(curve, &mut places);
    places.sort_by(f64::total_cmp);
    places.dedup_by(|next, kept| is_one_run(curve, [*kept, *next]));
    places
}

fn is_near(curve: &NurbsCurve3D, [a, b]: [f64; 2]) -> bool {
    vec3::dist(curve.eval(a), curve.eval(b)) < SAME_PLACE_CM
}

/// The two ends of a closed curve are one place, which is at the start.
fn settle_ends(curve: &NurbsCurve3D, places: &mut Vec<f64>) {
    let (start, end) = curve.domain();
    if !curve.meets_itself() {
        places.retain(|u| !is_near(curve, [*u, start]) && !is_near(curve, [*u, end]));
        return;
    }
    let at_end = places.iter_mut().filter(|u| is_near(curve, [**u, end]));
    at_end.for_each(|u| *u = start);
}

/// The curve does not leave the place between the two parameters. A loop also comes back to it.
fn is_one_run(curve: &NurbsCurve3D, [from, to]: [f64; 2]) -> bool {
    is_near(curve, [from, to]) && is_near(curve, [from, 0.5 * (from + to)])
}

/// The divisions that cut a curve at `places`, which rise: each one is a fraction of the parameter
/// range of the first piece that the division before it left. A closed curve opens at the first one.
///
/// # Example
/// ```ignore
/// assert_eq!(divisions((0.0, 1.0), false, &[0.25, 0.5]), [0.5, 0.5]);
/// ```
pub(crate) fn divisions((start, end): (f64, f64), is_closed: bool, places: &[f64]) -> Vec<f64> {
    if is_closed && places == [start] {
        return Vec::new();
    }
    let (mut from, mut to, mut is_whole) = (start, end, is_closed);
    let cut = places.iter().rev().map(|place| {
        // After the opening, the places before it come after the old end.
        let lap = if *place < from { end - start } else { 0.0 };
        let at = place + lap;
        let fraction = (at - from) / (to - from);
        if std::mem::take(&mut is_whole) {
            (from, to) = (at, at + end - start);
        } else {
            to = at;
        }
        fraction
    });
    cut.collect()
}
