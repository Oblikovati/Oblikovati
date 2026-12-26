// SPDX-License-Identifier: GPL-2.0-only
//! The greatest distance between two items that Measure reads (#4430).

use crate::sketch::{Sketch2D, SketchEntityId, SketchError};
use crate::tolerances::DIRECTION_TOL;
use std::f64::consts::TAU;

type Place = [f64; 2];

/// The part of an item that can be farthest from another item: its ends, and its round outline.
pub(super) struct Extent {
    ends: Vec<Place>,
    round: Option<Round>,
}

struct Round {
    center: Place,
    radius: f64,
    /// The start angle and the counterclockwise sweep.
    span: (f64, f64),
}

impl Extent {
    pub(super) fn straight(ends: Vec<Place>) -> Self {
        Self { ends, round: None }
    }

    /// `None` for a curve that is not a line, a circle, or an arc.
    pub(super) fn of_curve(
        sketch: &Sketch2D,
        id: SketchEntityId,
    ) -> Result<Option<Self>, SketchError> {
        let place = |id| sketch.point(id).map(|point| point.position);
        if let Ok(line) = sketch.line(id) {
            let ends = line.endpoints.into_iter().map(place);
            return Ok(Some(Self::straight(ends.collect::<Result<_, _>>()?)));
        }
        if let Ok(circle) = sketch.circle(id) {
            let center = place(circle.center)?;
            return Ok(Some(Self::full_circle(center, circle.radius)));
        }
        let Ok(arc) = sketch.arc(id) else {
            return Ok(None);
        };
        let points = [place(arc.center)?, place(arc.start)?, place(arc.end)?];
        Ok(Some(Self::arc(points, arc.counter_clockwise)))
    }

    fn full_circle(center: [f64; 2], radius: f64) -> Self {
        let span = (0.0, TAU);
        Self {
            ends: Vec::new(),
            round: Some(Round {
                center,
                radius,
                span,
            }),
        }
    }

    /// The span of an arc always goes counter-clockwise, also when the arc does not.
    fn arc([center, start, end]: [[f64; 2]; 3], counter_clockwise: bool) -> Self {
        let (from, to) = match counter_clockwise {
            true => (start, end),
            false => (end, start),
        };
        let from_angle = angle(center, from);
        let round = Round {
            center,
            radius: gap(center, start),
            span: (from_angle, (angle(center, to) - from_angle).rem_euclid(TAU)),
        };
        Self {
            ends: vec![start, end],
            round: Some(round),
        }
    }

    pub(super) fn is_point(&self) -> bool {
        self.ends.len() == 1 && self.round.is_none()
    }

    /// The farthest pair has an end of one item, or the line through its two places goes through
    /// both centers.
    pub(super) fn farthest_gap(&self, other: &Self) -> f64 {
        let from_ends = self.ends.iter().map(|end| other.farthest_from(*end));
        let to_ends = other.ends.iter().map(|end| self.farthest_from(*end));
        let through_centers = self.gap_through_centers(other);
        let gaps = from_ends.chain(to_ends).chain(through_centers);
        gaps.fold(0.0, f64::max)
    }

    fn farthest_from(&self, place: Place) -> f64 {
        let round = self.round.as_ref();
        let round = round.and_then(|round| round.opposite(place));
        let places = self.ends.iter().copied().chain(round);
        places.map(|at| gap(place, at)).fold(0.0, f64::max)
    }

    fn gap_through_centers(&self, other: &Self) -> Option<f64> {
        let (a, b) = (self.round.as_ref()?, other.round.as_ref()?);
        Some(gap(a.opposite(b.center)?, b.opposite(a.center)?))
    }
}

impl Round {
    /// The place on the outline that is farthest from `place`; `None` when the arc does not have
    /// it. Each place is equally far from the center, thus the start is as good as the others.
    fn opposite(&self, place: Place) -> Option<Place> {
        let (start, sweep) = self.span;
        let toward = match gap(place, self.center) > DIRECTION_TOL {
            true => angle(place, self.center),
            false => start,
        };
        let is_on_arc = (toward - start).rem_euclid(TAU) <= sweep;
        is_on_arc.then(|| {
            [
                self.center[0] + self.radius * toward.cos(),
                self.center[1] + self.radius * toward.sin(),
            ]
        })
    }
}

fn angle(from: Place, to: Place) -> f64 {
    (to[1] - from[1]).atan2(to[0] - from[0])
}

fn gap(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
