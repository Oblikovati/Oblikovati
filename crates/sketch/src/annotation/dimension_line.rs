// SPDX-License-Identifier: GPL-2.0-only
//! The line that shows what a sketch dimension measures: straight for a distance, and an arc for
//! an angle and for the length of an arc.

use super::anchors::{arc_span, circular, line_ends, point_at, toward, turn_to};
use crate::sketch::{
    DistanceMeasure, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId,
};
use crate::tolerances::DIRECTION_TOL;
use std::f64::consts::{PI, TAU};

type Point = [f64; 2];

/// The dimension line of an arc length stays at least this far outside the arc, as a factor.
const ARC_CLEARANCE: f64 = 1.15;

/// The angle between two points of a curved dimension line. A chord of 5 degrees stays within
/// 0.1 percent of the radius, which is less than one pixel for each arc that fits in a window.
const BEND_STEP: f64 = PI / 36.0;

/// A dimension line, and the measured points when the line is not on them.
#[derive(Debug, PartialEq)]
pub(super) struct MeasurementLine {
    pub line: [Point; 2],
    /// The points between the ends of a curved line; empty for a straight one.
    pub bend: Vec<Point>,
    pub witnesses: Option<[Point; 2]>,
}

impl MeasurementLine {
    fn on_geometry(line: [Point; 2]) -> Self {
        Self {
            line,
            bend: Vec::new(),
            witnesses: None,
        }
    }

    fn beside([a, b]: [Point; 2], line: [Point; 2]) -> Self {
        Self {
            line,
            bend: Vec::new(),
            witnesses: Some([a, b]),
        }
    }

    /// The arc around `center` from the angle `start` through `sweep`, beside the points `witnesses`.
    fn around(center: Point, radius: f64, [start, sweep]: [f64; 2], witnesses: [Point; 2]) -> Self {
        let on_arc = |part: f64| polar(center, radius, start + sweep * part);
        let steps = (sweep.abs() / BEND_STEP).ceil().max(1.0);
        let inner = (1..steps as usize).map(|step| on_arc(step as f64 / steps));
        Self {
            line: [on_arc(0.0), on_arc(1.0)],
            bend: inner.collect(),
            witnesses: Some(witnesses),
        }
    }
}

/// The line for the label at `label`. A dimension without a line gives no result.
pub(super) fn measurement_line(
    geometry: &Sketch2D,
    id: SketchConstraintId,
    label: Point,
) -> Option<MeasurementLine> {
    let mut rows = geometry.constraints().iter();
    let relation = &rows.find(|row| row.id == id)?.relation;
    linear_measurement_line(geometry, relation, label)
        .or_else(|| curved_measurement_line(geometry, relation, label))
}

fn linear_measurement_line(
    geometry: &Sketch2D,
    relation: &PlanarConstraint,
    label: Point,
) -> Option<MeasurementLine> {
    use PlanarConstraint as R;
    match relation {
        R::Distance {
            points, measure, ..
        } => distance_line(geometry, *points, *measure, label),
        R::Offset {
            point,
            line,
            linear_diameter,
            ..
        } => offset_line(geometry, (*point, *line), *linear_diameter, label),
        _ => radial_or_angle_line(geometry, relation, label),
    }
}

fn radial_or_angle_line(
    geometry: &Sketch2D,
    relation: &PlanarConstraint,
    label: Point,
) -> Option<MeasurementLine> {
    match relation {
        PlanarConstraint::Radius { curve, .. } => radial_line(geometry, *curve, label),
        PlanarConstraint::Diameter { curve, .. } => diameter_line(geometry, *curve, label),
        PlanarConstraint::Angle { lines, .. } => angle_line(geometry, *lines, label),
        _ => None,
    }
}

fn curved_measurement_line(
    geometry: &Sketch2D,
    relation: &PlanarConstraint,
    label: Point,
) -> Option<MeasurementLine> {
    match relation {
        PlanarConstraint::EllipseRadius { ellipse, .. } => {
            ellipse_line(geometry, (*ellipse, true), label)
        }
        PlanarConstraint::EllipseMinorRadius { ellipse, .. } => {
            ellipse_line(geometry, (*ellipse, false), label)
        }
        PlanarConstraint::ArcLength { arc, .. } => arc_length_line(geometry, *arc, label),
        PlanarConstraint::CircleOffset { source, offset, .. } => {
            circle_offset_line(geometry, [*source, *offset], label)
        }
        _ => None,
    }
}

fn distance_line(
    geometry: &Sketch2D,
    [a, b]: [SketchEntityId; 2],
    measure: DistanceMeasure,
    label: Point,
) -> Option<MeasurementLine> {
    let (a, b) = (point_at(geometry, a)?, point_at(geometry, b)?);
    let line = match measure {
        DistanceMeasure::Horizontal => [[a[0], label[1]], [b[0], label[1]]],
        DistanceMeasure::Vertical => [[label[0], a[1]], [label[0], b[1]]],
        DistanceMeasure::Aligned => aligned_line([a, b], label)?,
    };
    Some(MeasurementLine::beside([a, b], line))
}

/// A linear diameter measures to the mirror image of the point on the other side of the line.
fn offset_line(
    geometry: &Sketch2D,
    (point, line): (SketchEntityId, SketchEntityId),
    linear_diameter: bool,
    label: Point,
) -> Option<MeasurementLine> {
    let point = point_at(geometry, point)?;
    let [a, b] = line_ends(geometry, line)?;
    let along = toward(a, b)?;
    let distance = (point[0] - a[0]) * along[0] + (point[1] - a[1]) * along[1];
    let foot = [a[0] + distance * along[0], a[1] + distance * along[1]];
    let other = if linear_diameter {
        [2.0 * foot[0] - point[0], 2.0 * foot[1] - point[1]]
    } else {
        foot
    };
    let line = aligned_line([point, other], label)?;
    Some(MeasurementLine::beside([point, other], line))
}

/// The line between `a` and `b`, moved sideways until it goes through `label`.
fn aligned_line([a, b]: [Point; 2], label: Point) -> Option<[Point; 2]> {
    let [x, y] = toward(a, b)?;
    let side = (label[1] - a[1]) * x - (label[0] - a[0]) * y;
    Some([a, b].map(|end| [end[0] - side * y, end[1] + side * x]))
}

fn radial_line(
    geometry: &Sketch2D,
    curve: SketchEntityId,
    label: Point,
) -> Option<MeasurementLine> {
    let (center, radius) = circular(geometry, curve)?;
    let angle = match geometry.arc(curve) {
        Ok(_) => arc_leader_angle(geometry, curve, center, label)?,
        Err(_) => toward(center, label).map_or(0.0, |[x, y]| y.atan2(x)),
    };
    let on_curve = polar(center, radius, angle);
    Some(MeasurementLine::on_geometry([on_curve, label]))
}

/// A leader ends on the arc. When the label is beside the opening, it goes to the arc middle.
fn arc_leader_angle(
    geometry: &Sketch2D,
    curve: SketchEntityId,
    center: Point,
    label: Point,
) -> Option<f64> {
    let [start, sweep] = arc_span(geometry, curve)?;
    let middle = start + sweep / 2.0;
    let Some([x, y]) = toward(center, label) else {
        return Some(middle);
    };
    let wanted = turn_to(start, y.atan2(x), sweep >= 0.0);
    Some(if wanted.abs() <= sweep.abs() {
        start + wanted
    } else {
        middle
    })
}

fn diameter_line(
    geometry: &Sketch2D,
    curve: SketchEntityId,
    label: Point,
) -> Option<MeasurementLine> {
    let (center, radius) = circular(geometry, curve)?;
    let [x, y] = toward(center, label).unwrap_or([1.0, 0.0]);
    let reach = (label[0] - center[0]).hypot(label[1] - center[1]);
    let far = reach.max(radius);
    Some(MeasurementLine::on_geometry([
        [center[0] - radius * x, center[1] - radius * y],
        [center[0] + far * x, center[1] + far * y],
    ]))
}

/// A radius of an ellipse is the distance from its center to the end of one of its axes.
fn ellipse_line(
    geometry: &Sketch2D,
    (ellipse, major): (SketchEntityId, bool),
    label: Point,
) -> Option<MeasurementLine> {
    let ellipse = geometry.ellipse(ellipse).ok()?;
    let center = point_at(geometry, ellipse.center())?;
    let ([x, y], [long, short]) = (ellipse.major_axis(), ellipse.radii());
    let [x, y] = match major {
        true => [long * x, long * y],
        false => [-short * y, short * x],
    };
    // The end on the side of the label, thus the dimension line does not cross the ellipse.
    let side = (label[0] - center[0]) * x + (label[1] - center[1]) * y;
    let way = if side < 0.0 { -1.0 } else { 1.0 };
    let end = [center[0] + way * x, center[1] + way * y];
    let line = aligned_line([center, end], label)?;
    Some(MeasurementLine::beside([center, end], line))
}

fn circle_offset_line(
    geometry: &Sketch2D,
    [source, offset]: [SketchEntityId; 2],
    label: Point,
) -> Option<MeasurementLine> {
    let (center, first) = circular(geometry, source)?;
    let (_, second) = circular(geometry, offset)?;
    let [x, y] = toward(center, label).unwrap_or([1.0, 0.0]);
    let on_ray = |radius: f64| [center[0] + radius * x, center[1] + radius * y];
    Some(MeasurementLine::on_geometry([
        on_ray(first),
        on_ray(second),
    ]))
}

fn arc_length_line(
    geometry: &Sketch2D,
    curve: SketchEntityId,
    label: Point,
) -> Option<MeasurementLine> {
    let (center, radius) = circular(geometry, curve)?;
    let arc = geometry.arc(curve).ok()?;
    let ends = [point_at(geometry, arc.start)?, point_at(geometry, arc.end)?];
    let reach = (label[0] - center[0]).hypot(label[1] - center[1]);
    let reach = reach.max(radius * ARC_CLEARANCE);
    let span = arc_span(geometry, curve)?;
    Some(MeasurementLine::around(center, reach, span, ends))
}

/// Where a label is between two lines that cross.
pub(super) struct Sector {
    pub(super) corner: Point,
    pub(super) directions: [Point; 2],
    /// The distance from the corner to the label.
    pub(super) reach: f64,
    /// The label along each direction; a negative one is on the other side of the corner.
    pub(super) signs: [f64; 2],
}

/// `None` for parallel lines.
pub(super) fn sector(first: [Point; 2], second: [Point; 2], label: Point) -> Option<Sector> {
    let (u, v) = (toward(first[0], first[1])?, toward(second[0], second[1])?);
    let det = cross(u, v);
    if det.abs() <= DIRECTION_TOL {
        return None;
    }
    let between = [second[0][0] - first[0][0], second[0][1] - first[0][1]];
    let corner = polar_along(first[0], u, cross(between, v) / det);
    let arm = [label[0] - corner[0], label[1] - corner[1]];
    Some(Sector {
        corner,
        directions: [u, v],
        reach: arm[0].hypot(arm[1]),
        signs: [cross(arm, v) / det, cross(u, arm) / det],
    })
}

/// The parts of the way to `label` along two lines; different signs are a supplement sector.
///
/// # Example
/// `sector_signs([[0., 0.], [1., 0.]], [[0., 0.], [0., 1.]], [-2., 3.]) == Some([-2., 3.])`
pub(crate) fn sector_signs(
    first: [Point; 2],
    second: [Point; 2],
    label: Point,
) -> Option<[f64; 2]> {
    sector(first, second, label).map(|sector| sector.signs)
}

/// The arc of the angle in the sector that contains the label.
fn angle_line(
    geometry: &Sketch2D,
    [first, second]: [SketchEntityId; 2],
    label: Point,
) -> Option<MeasurementLine> {
    let (first, second) = (line_ends(geometry, first)?, line_ends(geometry, second)?);
    let place = sector(first, second, label)?;
    Some(angle_sector_line(first, second, place))
}

fn angle_sector_line(first: [Point; 2], second: [Point; 2], place: Sector) -> MeasurementLine {
    let tip = |side: usize| {
        polar_along(
            place.corner,
            place.directions[side],
            place.reach.copysign(place.signs[side]),
        )
    };
    let (first_tip, second_tip) = (tip(0), tip(1));
    let witnesses = [nearest(first, first_tip), nearest(second, second_tip)];
    let [start, end] = [first_tip, second_tip].map(|tip| angle_of(place.corner, tip));
    // Two lines that cross make an angle below 180 degrees, thus the short way is in the sector.
    let sweep = (end - start + PI).rem_euclid(TAU) - PI;
    MeasurementLine::around(place.corner, place.reach, [start, sweep], witnesses)
}

fn nearest([a, b]: [Point; 2], target: Point) -> Point {
    let distance = |end: Point| (end[0] - target[0]).hypot(end[1] - target[1]);
    if distance(a) <= distance(b) { a } else { b }
}

fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn polar_along(from: Point, direction: Point, distance: f64) -> Point {
    [
        from[0] + direction[0] * distance,
        from[1] + direction[1] * distance,
    ]
}

fn polar(center: Point, radius: f64, angle: f64) -> Point {
    polar_along(center, [angle.cos(), angle.sin()], radius)
}

fn angle_of(center: Point, point: Point) -> f64 {
    (point[1] - center[1]).atan2(point[0] - center[0])
}
