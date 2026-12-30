// SPDX-License-Identifier: GPL-2.0-only
//! Curves at one distance from a connected chain of curves (#4430). The corners stay corners: two
//! neighbours of the result end where their offset curves cross.

use super::{
    Sketch2D, SketchArc2D, SketchEllipse2D, SketchEntityId, SketchError,
    offset_corner::{Track, crossing_near, distance, swept},
};
use crate::tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL};

/// One curve of the chain. The distance of a curve is positive on its left side, for a user who
/// goes along the first curve and then along the chain.
#[derive(Clone, Debug)]
pub(super) struct ChainCurve {
    pub id: SketchEntityId,
    pub shape: ChainShape,
    /// -1 when the way along the chain is the other way along this curve.
    pub turn: f64,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum ChainShape {
    Line([[f64; 2]; 2]),
    Circle {
        center: SketchEntityId,
        at: [f64; 2],
        radius: f64,
    },
    Arc {
        center: SketchEntityId,
        at: [f64; 2],
        ends: [[f64; 2]; 2],
        ccw: bool,
    },
    Ellipse(SketchEllipse2D, [f64; 2]),
}

/// An end of a curve: the number of the curve in the chain, and the number of the end.
type ChainEnd = (usize, usize);

/// A connected chain of lines, arcs, circles, and ellipses.
#[derive(Clone, Debug)]
pub(crate) struct OffsetChain {
    pub(super) curves: Vec<ChainCurve>,
    joints: Vec<[ChainEnd; 2]>,
}

/// The shapes of the result, one for each curve of the chain.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum OffsetShape {
    Line([[f64; 2]; 2]),
    Circle(f64),
    Arc([[f64; 2]; 2]),
    Ellipse([f64; 2]),
}

fn refused(subject: impl std::fmt::Display, expected: &str) -> SketchError {
    SketchError::Definition(format!("offset of {subject}: expected {expected}"))
}

impl OffsetChain {
    /// The chain of `ids`; the first one gives the side with a positive distance.
    pub(crate) fn of(sketch: &Sketch2D, ids: &[SketchEntityId]) -> Result<Self, SketchError> {
        let curves: Result<Vec<_>, _> = ids.iter().map(|id| chain_curve(sketch, *id)).collect();
        let mut chain = Self {
            curves: curves?,
            joints: Vec::new(),
        };
        chain.joints = chain.find_joints();
        chain.turn_curves()?;
        Ok(chain)
    }

    /// The places where exactly two ends meet. Where more curves meet, each one ends alone.
    fn find_joints(&self) -> Vec<[ChainEnd; 2]> {
        let mut ends: Vec<(ChainEnd, [f64; 2])> = Vec::new();
        for (number, curve) in self.curves.iter().enumerate() {
            let places = curve.shape.ends().into_iter().flatten().enumerate();
            ends.extend(places.map(|(end, at)| ((number, end), at)));
        }
        let mut joints = Vec::new();
        for (end, at) in &ends {
            let near =
                |other: &&(ChainEnd, [f64; 2])| distance(other.1, *at) <= GEOMETRIC_COINCIDENCE_TOL;
            let meeting: Vec<ChainEnd> = ends.iter().filter(near).map(|it| it.0).collect();
            if let [first, second] = meeting[..]
                && first == *end
                && first.0 != second.0
            {
                joints.push([first, second]);
            }
        }
        joints
    }

    fn turn_curves(&mut self) -> Result<(), SketchError> {
        let turns = self.turns();
        for (curve, turn) in self.curves.iter_mut().zip(turns) {
            curve.turn = turn.ok_or_else(|| {
                refused(format!("curve {}", curve.id.0), "curves that are connected")
            })?;
        }
        Ok(())
    }

    /// Two neighbours go the same way when the end of one is the start of the other. A curve
    /// without a connection to the first one has no turn.
    fn turns(&self) -> Vec<Option<f64>> {
        let mut turns: Vec<Option<f64>> = vec![None; self.curves.len()];
        let mut waiting = vec![0];
        if let Some(first) = turns.first_mut() {
            *first = Some(1.0);
        }
        while let Some(number) = waiting.pop() {
            let turn = turns[number].unwrap_or(1.0);
            for (next, same) in self.neighbours(number) {
                if turns[next].is_none() {
                    turns[next] = Some(if same { turn } else { -turn });
                    waiting.push(next);
                }
            }
        }
        turns
    }

    fn neighbours(&self, number: usize) -> Vec<(usize, bool)> {
        let joints = self.joints.iter();
        let next = joints.filter_map(|[a, b]| match (a.0 == number, b.0 == number) {
            (true, _) => Some((b.0, a.1 != b.1)),
            (_, true) => Some((a.0, a.1 != b.1)),
            _ => None,
        });
        next.collect()
    }

    /// The distance of `point` from the nearest curve; positive on the left side of the chain.
    pub(crate) fn distance_to(&self, point: [f64; 2]) -> f64 {
        let mut nearest = (f64::INFINITY, 0.0_f64);
        for curve in &self.curves {
            let (reach, side) = curve.shape.reach_and_side(point);
            let is_nearer = reach < nearest.0 - GEOMETRIC_COINCIDENCE_TOL;
            // At a corner two curves are equally near. The result goes through the point only at
            // the larger distance.
            let ties = reach <= nearest.0 + GEOMETRIC_COINCIDENCE_TOL;
            if is_nearer || (ties && side.abs() > nearest.1.abs()) {
                nearest = (reach, side * curve.turn);
            }
        }
        nearest.1
    }

    /// The side of a closed chain that is inside; the left side of an open chain.
    pub(crate) fn inward(&self) -> f64 {
        let is_closed = self.joints.len() == self.curves.len();
        let area: f64 = self
            .curves
            .iter()
            .map(|curve| curve.shape.area() * curve.turn)
            .sum();
        if is_closed && area < 0.0 { -1.0 } else { 1.0 }
    }

    /// The side of the first curve that makes a round curve larger; the left side of a line.
    pub(crate) fn outward(&self) -> f64 {
        match self.curves.first().map(|curve| curve.shape) {
            Some(ChainShape::Line(_) | ChainShape::Arc { ccw: false, .. }) | None => 1.0,
            _ => -1.0,
        }
    }

    /// The shapes at `offset` from the chain, or the reason why there are none.
    pub(crate) fn shapes_at(&self, offset: f64) -> Result<Vec<OffsetShape>, SketchError> {
        let tracks = self.curves.iter();
        let tracks: Result<Vec<_>, _> = tracks.map(|curve| curve.track(offset)).collect();
        let tracks = tracks?;
        let ends = self.corners(&tracks)?;
        let curves = self.curves.iter().zip(&tracks).zip(ends);
        curves
            .map(|((curve, track), ends)| curve.shape_on(track, ends))
            .collect()
    }

    /// The ends of each curve on its track. Tangent neighbours still touch after the offset.
    fn corners(&self, tracks: &[Track]) -> Result<Vec<Option<[[f64; 2]; 2]>>, SketchError> {
        let curves = self.curves.iter().zip(tracks);
        let mut ends: Vec<_> = curves
            .map(|(curve, track)| Some(curve.shape.ends()?.map(|at| track.moved(at))))
            .collect();
        for joint in &self.joints {
            let [(a, start), (b, end)] = *joint;
            let (Some(first), Some(second)) = (ends[a], ends[b]) else {
                continue;
            };
            let corner = self.meeting_place([a, b], tracks, [first[start], second[end]])?;
            for (curve, side) in *joint {
                if let Some(places) = ends[curve].as_mut() {
                    places[side] = corner;
                }
            }
        }
        Ok(ends)
    }

    /// The corner between two neighbours, whose ends are at the places `moved` now.
    fn meeting_place(
        &self,
        [a, b]: [usize; 2],
        tracks: &[Track],
        moved: [[f64; 2]; 2],
    ) -> Result<[f64; 2], SketchError> {
        crossing_near([&tracks[a], &tracks[b]], moved).ok_or_else(|| {
            let [a, b] = [a, b].map(|curve| self.curves[curve].id.0);
            let ids = format!("curves {a} and {b}");
            refused(ids, "a distance at which they still meet")
        })
    }

    /// The number of the corner at each end of each curve; an end without a neighbour has its own.
    pub(super) fn corner_numbers(&self) -> Vec<[usize; 2]> {
        let mut numbers: Vec<[usize; 2]> = (0..self.curves.len())
            .map(|curve| [2 * curve, 2 * curve + 1])
            .collect();
        for [(a, start), (b, end)] in &self.joints {
            numbers[*b][*end] = numbers[*a][*start];
        }
        numbers
    }
}

fn chain_curve(sketch: &Sketch2D, id: SketchEntityId) -> Result<ChainCurve, SketchError> {
    Ok(ChainCurve {
        id,
        shape: chain_shape(sketch, id)?,
        turn: 1.0,
    })
}

fn chain_shape(sketch: &Sketch2D, id: SketchEntityId) -> Result<ChainShape, SketchError> {
    let at = |point| sketch.point(point).map(|point| point.position);
    if let Ok(line) = sketch.line(id) {
        let [a, b] = line.endpoints;
        return line_shape(id, [at(a)?, at(b)?]);
    }
    if let Ok(circle) = sketch.circle(id) {
        return Ok(ChainShape::Circle {
            center: circle.center,
            at: at(circle.center)?,
            radius: circle.radius,
        });
    }
    match sketch.arc(id) {
        Ok(arc) => arc_shape(sketch, arc),
        Err(_) => ellipse_shape(sketch, id),
    }
}

fn arc_shape(sketch: &Sketch2D, arc: &SketchArc2D) -> Result<ChainShape, SketchError> {
    let at = |point| sketch.point(point).map(|point| point.position);
    Ok(ChainShape::Arc {
        center: arc.center,
        at: at(arc.center)?,
        ends: [at(arc.start)?, at(arc.end)?],
        ccw: arc.counter_clockwise,
    })
}

fn line_shape(id: SketchEntityId, ends: [[f64; 2]; 2]) -> Result<ChainShape, SketchError> {
    match distance(ends[0], ends[1]) > DIRECTION_TOL {
        true => Ok(ChainShape::Line(ends)),
        false => Err(refused(format!("line {}", id.0), "a line with a length")),
    }
}

/// The last kind of source, thus another entity gives the message with all kinds.
fn ellipse_shape(sketch: &Sketch2D, id: SketchEntityId) -> Result<ChainShape, SketchError> {
    let ellipse = sketch.ellipse(id).map_err(|_| {
        let subject = format!("entity {}", id.0);
        refused(subject, "a line, circle, arc, or ellipse")
    })?;
    let center = sketch.point(ellipse.center())?.position;
    Ok(ChainShape::Ellipse(*ellipse, center))
}

impl ChainShape {
    /// The two ends of an open curve.
    fn ends(&self) -> Option<[[f64; 2]; 2]> {
        match self {
            Self::Line(ends) | Self::Arc { ends, .. } => Some(*ends),
            Self::Circle { .. } | Self::Ellipse(..) => None,
        }
    }

    /// The way from `point` to this curve, and the distance from its full track, positive on the
    /// left side. A circle and an ellipse go counterclockwise.
    fn reach_and_side(&self, point: [f64; 2]) -> (f64, f64) {
        match self {
            Self::Line(ends) => line_reach(*ends, point),
            Self::Circle { at, radius, .. } => {
                let side = radius - distance(*at, point);
                (side.abs(), side)
            }
            Self::Arc { at, ends, ccw, .. } => arc_reach(*at, *ends, *ccw, point),
            Self::Ellipse(ellipse, at) => {
                let side = -ellipse_growth(ellipse, *at, point);
                (side.abs(), side)
            }
        }
    }

    /// The part of the area of a closed chain that is between this curve and the origin.
    fn area(&self) -> f64 {
        let of_chord = |[a, b]: [[f64; 2]; 2]| (a[0] * b[1] - a[1] * b[0]) / 2.0;
        match self {
            Self::Line(ends) => of_chord(*ends),
            Self::Arc { at, ends, ccw, .. } => {
                let sweep = swept(*at, *ends, *ccw);
                let radius = distance(*at, ends[0]);
                let cap = radius * radius * (sweep - sweep.sin()) / 2.0;
                of_chord(*ends) + if *ccw { cap } else { -cap }
            }
            Self::Circle { .. } | Self::Ellipse(..) => 1.0,
        }
    }
}

fn line_reach([a, b]: [[f64; 2]; 2], point: [f64; 2]) -> (f64, f64) {
    let length = distance(a, b);
    let along = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
    let from = [point[0] - a[0], point[1] - a[1]];
    let side = along[0] * from[1] - along[1] * from[0];
    let place = along[0] * from[0] + along[1] * from[1];
    let beyond = place - place.clamp(0.0, length);
    (side.hypot(beyond), side)
}

fn arc_reach(center: [f64; 2], ends: [[f64; 2]; 2], ccw: bool, point: [f64; 2]) -> (f64, f64) {
    let inside = distance(center, ends[0]) - distance(center, point);
    let side = if ccw { inside } else { -inside };
    let is_beside = swept(center, [ends[0], point], ccw) <= swept(center, ends, ccw);
    let to_ends = distance(ends[0], point).min(distance(ends[1], point));
    (if is_beside { side.abs() } else { to_ends }, side)
}

/// How much both radii of the ellipse must grow until the ellipse goes through `point`.
fn ellipse_growth(ellipse: &SketchEllipse2D, center: [f64; 2], point: [f64; 2]) -> f64 {
    let across = along_axes(ellipse, center, point);
    let radii = ellipse.radii();
    let is_outside = |growth: f64| {
        let [x, y] = [0, 1].map(|i| across[i] / (radii[i] + growth));
        x * x + y * y > 1.0
    };
    // The value falls as the radii grow, thus one root is between a flat ellipse and the circle
    // through the point.
    let mut limits = [-radii[0].min(radii[1]), distance(center, point)];
    for _ in 0..HALVINGS {
        let middle = (limits[0] + limits[1]) / 2.0;
        limits[usize::from(!is_outside(middle))] = middle;
    }
    (limits[0] + limits[1]) / 2.0
}

/// The place of `point` from the center, along the major and the minor axis.
fn along_axes(ellipse: &SketchEllipse2D, center: [f64; 2], point: [f64; 2]) -> [f64; 2] {
    let axis = ellipse.major_axis();
    let from = [point[0] - center[0], point[1] - center[1]];
    [
        from[0] * axis[0] + from[1] * axis[1],
        from[1] * axis[0] - from[0] * axis[1],
    ]
}

/// Each step halves the interval, thus the result has the full precision of the numbers.
const HALVINGS: usize = 64;

impl ChainCurve {
    fn track(&self, offset: f64) -> Result<Track, SketchError> {
        let left = offset * self.turn;
        self.track_at(left).ok_or_else(|| {
            let subject = format!("curve {} by {left} cm", self.id.0);
            refused(subject, "a radius that stays positive")
        })
    }

    /// The full curve at `left` from this one; `None` when no circle or ellipse is left.
    fn track_at(&self, left: f64) -> Option<Track> {
        match self.shape {
            ChainShape::Line(ends) => Some(Track::beside(ends, left)),
            ChainShape::Circle { at, radius, .. } => Track::round(at, [radius, radius - left]),
            ChainShape::Arc { at, ends, ccw, .. } => {
                let radius = distance(at, ends[0]);
                let change = if ccw { -left } else { left };
                Track::round(at, [radius, radius + change])
            }
            ChainShape::Ellipse(ellipse, at) => {
                let [major, minor] = ellipse.radii();
                Track::round(at, [major.min(minor), major.min(minor) - left])
            }
        }
    }

    fn shape_on(
        &self,
        track: &Track,
        ends: Option<[[f64; 2]; 2]>,
    ) -> Result<OffsetShape, SketchError> {
        self.part_on(track, ends).ok_or_else(|| {
            let subject = format!("curve {}", self.id.0);
            refused(subject, "a distance that leaves a part")
        })
    }

    /// The part of the track between its new ends; `None` when no part is left.
    fn part_on(&self, track: &Track, ends: Option<[[f64; 2]; 2]>) -> Option<OffsetShape> {
        Some(match self.shape {
            ChainShape::Line(before) => {
                OffsetShape::Line(ends.filter(|ends| keeps_direction(before, *ends))?)
            }
            ChainShape::Arc {
                at, ends: old, ccw, ..
            } => {
                let sweep = |ends| swept(at, ends, ccw);
                OffsetShape::Arc(ends.filter(|ends| keeps_sweep([sweep(old), sweep(*ends)]))?)
            }
            ChainShape::Circle { radius, .. } => OffsetShape::Circle(radius + track.growth()),
            ChainShape::Ellipse(ellipse, _) => {
                OffsetShape::Ellipse(ellipse.radii().map(|it| it + track.growth()))
            }
        })
    }
}

/// A line that turned around was between two neighbours that are nearer than the distance.
fn keeps_direction(before: [[f64; 2]; 2], after: [[f64; 2]; 2]) -> bool {
    let way = |[a, b]: [[f64; 2]; 2]| [b[0] - a[0], b[1] - a[1]];
    let (old, new) = (way(before), way(after));
    let along = (old[0] * new[0] + old[1] * new[1]) / old[0].hypot(old[1]);
    along > GEOMETRIC_COINCIDENCE_TOL
}

/// An arc that turned around goes nearly the full circle, or its other part.
fn keeps_sweep([before, after]: [f64; 2]) -> bool {
    (after - before).abs() < std::f64::consts::PI && after > DIRECTION_TOL
}

#[cfg(test)]
#[path = "offset_chain_tests.rs"]
mod tests;
