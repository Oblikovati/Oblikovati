// SPDX-License-Identifier: GPL-2.0-only
//! Where the profile curves of a sketch meet, for the checks of Sketch Doctor.

use super::curves::ProfileCurve;
use crate::{
    kernel::planar_curve::{
        PlanarGeometry, PlanarIntersectionPoint, PlanarIntersectionReport, PlanarOverlap,
        intersect_planar_curve_with_itself, intersect_planar_curves, sketch::default_split_options,
    },
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_foundation::DomainError;
use std::{collections::BTreeSet, fmt::Display};

/// The meetings of all pairs of curves; a number is the place of the curve in the list.
#[derive(Default)]
pub(super) struct Contacts {
    /// Pairs that meet inside both curves.
    pub crossings: Vec<[usize; 2]>,
    /// Curves that cross themselves away from their ends.
    pub self_crossings: Vec<usize>,
    /// Pairs that have a common part.
    pub overlaps: Vec<[usize; 2]>,
    /// The ends, as (curve, end), that are on the inside of another curve.
    pub ends_on_curves: BTreeSet<(usize, usize)>,
}

pub(super) fn contacts(curves: &[ProfileCurve]) -> Result<Contacts, DomainError> {
    let mut found = Contacts::default();
    let mut order: Vec<usize> = (0..curves.len()).collect();
    let left = |curve: usize| curves[curve].limits[0][0];
    order.sort_by(|a, b| left(*a).total_cmp(&left(*b)).then(a.cmp(b)));
    collect_pair_contacts(curves, &order, &mut found)?;
    for (number, curve) in curves.iter().enumerate() {
        if crosses_itself(curve)? {
            found.self_crossings.push(number);
        }
    }
    found.crossings.sort_unstable();
    found.crossings.dedup();
    found.overlaps.sort_unstable();
    Ok(found)
}

fn collect_pair_contacts(
    curves: &[ProfileCurve],
    order: &[usize],
    found: &mut Contacts,
) -> Result<(), DomainError> {
    for (place, &first) in order.iter().enumerate() {
        let right = curves[first].limits[1][0] + GEOMETRIC_COINCIDENCE_TOL;
        let near = order[place + 1..].iter();
        for &second in near.take_while(|s| curves[**s].limits[0][0] <= right) {
            if boxes_meet(&curves[first], &curves[second]) {
                let pair = [first.min(second), first.max(second)];
                found.add(curves, pair, &meetings(curves, pair)?);
            }
        }
    }
    Ok(())
}

/// Only a free curve can cross itself; a line, a circle, and an ellipse cannot.
fn crosses_itself(curve: &ProfileCurve) -> Result<bool, DomainError> {
    if !matches!(curve.shape.geometry, PlanarGeometry::Spline(_)) {
        return Ok(false);
    }
    let options = default_split_options().intersection;
    let found = intersect_planar_curve_with_itself(&curve.shape, options);
    let found = found.map_err(|cause| no_intersection(&[curve], &cause))?;
    let mut points = found.points.iter();
    Ok(points.any(|point| end_at(curve, point.position).is_none()))
}

fn no_intersection(curves: &[&ProfileCurve], cause: &impl Display) -> DomainError {
    let names: Vec<_> = curves.iter().map(|curve| curve.id.0.to_string()).collect();
    DomainError::Validation {
        subject: format!("Sketch Doctor, curves {}", names.join(" and ")),
        expected: format!("curves that can be intersected: {cause}"),
    }
}

fn boxes_meet(a: &ProfileCurve, b: &ProfileCurve) -> bool {
    let ([a_low, a_high], [b_low, b_high]) = (a.limits, b.limits);
    a_low[1] <= b_high[1] + GEOMETRIC_COINCIDENCE_TOL
        && b_low[1] <= a_high[1] + GEOMETRIC_COINCIDENCE_TOL
}

fn meetings(
    curves: &[ProfileCurve],
    pair: [usize; 2],
) -> Result<PlanarIntersectionReport, DomainError> {
    let [a, b] = pair.map(|curve| &curves[curve]);
    let options = default_split_options().intersection;
    intersect_planar_curves(&a.shape, &b.shape, options)
        .map_err(|cause| no_intersection(&[a, b], &cause))
}

impl Contacts {
    fn add(&mut self, curves: &[ProfileCurve], pair: [usize; 2], found: &PlanarIntersectionReport) {
        for point in &found.points {
            if self.note_ends(curves, pair, point) {
                self.crossings.push(pair);
            }
        }
        for overlap in &found.overlaps {
            for point in [&overlap.first, &overlap.last].into_iter().flatten() {
                self.note_ends(curves, pair, point);
            }
        }
        let closed = pair.iter().any(|curve| curves[*curve].ends.is_empty());
        if found.overlaps.iter().any(|part| closed || is_long(part)) {
            self.overlaps.push(pair);
        }
    }

    /// Keep an end that is on the inside of the other curve; true when no curve ends here.
    fn note_ends(
        &mut self,
        curves: &[ProfileCurve],
        [a, b]: [usize; 2],
        point: &PlanarIntersectionPoint,
    ) -> bool {
        let ends = [a, b].map(|curve| end_at(&curves[curve], point.position));
        match ends {
            [None, None] => return true,
            [Some(end), None] => drop(self.ends_on_curves.insert((a, end))),
            [None, Some(end)] => drop(self.ends_on_curves.insert((b, end))),
            [Some(_), Some(_)] => {}
        }
        false
    }
}

fn end_at(curve: &ProfileCurve, at: [f64; 2]) -> Option<usize> {
    let mut ends = curve.ends.iter();
    ends.position(|end| distance(end.at, at) <= GEOMETRIC_COINCIDENCE_TOL)
}

/// Two curves that continue each other can report their common end as an overlap without length.
fn is_long(part: &PlanarOverlap) -> bool {
    match (&part.first, &part.last) {
        (Some(first), Some(last)) => {
            distance(first.position, last.position) > GEOMETRIC_COINCIDENCE_TOL
        }
        _ => true,
    }
}

pub(super) fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
