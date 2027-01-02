// SPDX-License-Identifier: GPL-2.0-only
//! Curves that continue each other as one line with one place and one length (#4405).

use super::super::{NurbsCurve3D, curve_tools::reverse_curve};
use super::measured_radius::{interpolate, length_fractions};
use crate::{tolerances, vec3};
use std::borrow::Cow;

/// The number of parts of each curve in the table of lengths.
const PARTS: usize = 256;
/// Each step halves the distance to the nearest place.
const NEAREST_STEPS: usize = 32;

/// The place `i + t` is at the part `t` (0 to 1) of the domain of curve `i`.
pub(super) struct ContactLine<'a> {
    curves: Vec<Cow<'a, NurbsCurve3D>>,
    places: Vec<f64>,
    lengths: Vec<f64>,
}

impl<'a> ContactLine<'a> {
    pub(super) fn new(curves: &'a [NurbsCurve3D]) -> Result<Self, String> {
        let curves = end_to_end(curves)?;
        let steps = curves.len() * PARTS;
        let places: Vec<f64> = (0..=steps).map(|i| i as f64 / PARTS as f64).collect();
        let mut line = Self {
            curves,
            places,
            lengths: Vec::new(),
        };
        let points: Vec<_> = line.places.iter().map(|at| line.eval(*at)).collect();
        line.lengths = length_fractions(&points);
        Ok(line)
    }

    pub(super) fn eval(&self, place: f64) -> [f64; 3] {
        let last = self.curves.len() - 1;
        let index = (place.max(0.0) as usize).min(last);
        let (first, end) = self.curves[index].domain();
        self.curves[index].eval(first + (place - index as f64) * (end - first))
    }

    /// The unit direction of the line at `place`.
    pub(super) fn direction(&self, place: f64) -> Option<[f64; 3]> {
        let last = self.curves.len() - 1;
        let index = (place.max(0.0) as usize).min(last);
        let (first, end) = self.curves[index].domain();
        self.curves[index].unit_tangent(first + (place - index as f64) * (end - first))
    }

    /// The fractions of the length where one curve ends and the next one starts.
    pub(super) fn joints(&self) -> Vec<f64> {
        let places = 1..self.curves.len();
        places.map(|place| self.length_at(place as f64)).collect()
    }

    /// The largest turn in degrees between two curves that continue each other, and its joint.
    pub(super) fn sharpest_joint(&self) -> Option<(usize, f64)> {
        let turn = |(index, pair): (usize, &[Cow<'_, NurbsCurve3D>])| {
            let end = pair[0].unit_tangent(pair[0].domain().1)?;
            let start = pair[1].unit_tangent(pair[1].domain().0)?;
            let sine = vec3::norm(vec3::cross(end, start));
            let turn = sine.atan2(vec3::dot(end, start)).to_degrees();
            Some((index + 1, turn))
        };
        let turns = self.curves.windows(2).enumerate().filter_map(turn);
        turns.max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The part of the length (0 to 1) before `place`.
    pub(super) fn length_at(&self, place: f64) -> f64 {
        interpolate(&self.places, &self.lengths, place)
    }

    /// The part of the length (0 to 1) before the place that is nearest to `point`.
    pub(super) fn nearest_length(&self, point: [f64; 3]) -> f64 {
        let gap = |place: &f64| vec3::dist(self.eval(*place), point);
        let nearer = |a: &f64, b: &f64| gap(a).total_cmp(&gap(b));
        let places = self.places.iter().copied();
        let mut best = places.min_by(nearer).unwrap_or_default();
        let mut step = 1.0 / PARTS as f64;
        let last = self.curves.len() as f64;
        for _ in 0..NEAREST_STEPS {
            step *= 0.5;
            let near = [best, best - step, best + step];
            let near = near.into_iter().filter(|at| (0.0..=last).contains(at));
            best = near.min_by(nearer).unwrap_or(best);
        }
        self.length_at(best)
    }

    pub(super) fn place_at(&self, length: f64) -> f64 {
        interpolate(&self.lengths, &self.places, length)
    }
}

fn ends(curve: &NurbsCurve3D) -> [[f64; 3]; 2] {
    let (start, end) = curve.domain();
    [curve.eval(start), curve.eval(end)]
}

/// The distance to the nearer end of `to`, and whether that is its last point.
fn gap(from: [f64; 3], to: &NurbsCurve3D) -> (f64, bool) {
    let [start, end] = ends(to).map(|it| vec3::dist(from, it));
    (start.min(end), end < start)
}

fn turned(curve: &NurbsCurve3D, is_reversed: bool) -> Cow<'_, NurbsCurve3D> {
    match is_reversed {
        true => Cow::Owned(reverse_curve(curve)),
        false => Cow::Borrowed(curve),
    }
}

/// Turn the curves, thus each one starts where the one before it ends.
fn end_to_end(curves: &[NurbsCurve3D]) -> Result<Vec<Cow<'_, NurbsCurve3D>>, String> {
    let first = curves.first().ok_or("a fillet needs a contact line")?;
    let starts_reversed = curves.get(1).is_some_and(|next| {
        let [start, end] = ends(first).map(|from| gap(from, next).0);
        start < end
    });
    let mut line = vec![turned(first, starts_reversed)];
    for (index, curve) in curves.iter().enumerate().skip(1) {
        let (distance, is_reversed) = gap(ends(&line[index - 1])[1], curve);
        if distance > tolerances::SPATIAL_CLOSURE_TOL_CM {
            return Err(format!(
                "contact curve {index} starts {distance:.3e} cm from the curve before it: \
                 expected curves that continue each other"
            ));
        }
        line.push(turned(curve, is_reversed));
    }
    Ok(line)
}

#[cfg(test)]
#[path = "contact_line_tests.rs"]
mod tests;
