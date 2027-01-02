// SPDX-License-Identifier: GPL-2.0-only
//! Positions on sketch geometry where a label or a mark can stand.

use crate::sketch::{Sketch2D, SketchAxisOperand, SketchEntityId};
use crate::tolerances::DIRECTION_TOL;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

type Point = [f64; 2];

/// Part of the radius between the center of an ellipse and the mark on its axis.
const ELLIPSE_AXIS_PART: f64 = 0.55;

pub(super) fn point_at(geometry: &Sketch2D, point: SketchEntityId) -> Option<Point> {
    geometry.point(point).ok().map(|point| point.position)
}

pub(crate) fn line_ends(geometry: &Sketch2D, line: SketchEntityId) -> Option<[Point; 2]> {
    let [a, b] = geometry.line(line).ok()?.endpoints;
    Some([point_at(geometry, a)?, point_at(geometry, b)?])
}

/// The position at `part` of the line, 0 at the start and 1 at the end.
pub(super) fn on_line(geometry: &Sketch2D, line: SketchEntityId, part: f64) -> Option<Point> {
    Some(between(line_ends(geometry, line)?, part))
}

pub(super) fn between([a, b]: [Point; 2], part: f64) -> Point {
    [a[0] + (b[0] - a[0]) * part, a[1] + (b[1] - a[1]) * part]
}

/// The unit direction from `a` to `b`; equal points have none.
pub(super) fn toward(a: Point, b: Point) -> Option<Point> {
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let length = x.hypot(y);
    (length.is_finite() && length > DIRECTION_TOL).then_some([x / length, y / length])
}

/// Center and radius of a circle or an arc.
pub(super) fn circular(geometry: &Sketch2D, curve: SketchEntityId) -> Option<(Point, f64)> {
    if let Ok(circle) = geometry.circle(curve) {
        return Some((point_at(geometry, circle.center)?, circle.radius));
    }
    let arc = geometry.arc(curve).ok()?;
    let center = point_at(geometry, arc.center)?;
    let start = point_at(geometry, arc.start)?;
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    (radius.is_finite() && radius > DIRECTION_TOL).then_some((center, radius))
}

/// The upper side of a round curve: right for the first curve of a pair, left for the second.
pub(super) fn on_round_curve(
    geometry: &Sketch2D,
    curve: SketchEntityId,
    second: bool,
) -> Option<Point> {
    let side = if second { -1.0 } else { 1.0 };
    if let Ok(ellipse) = geometry.ellipse(curve) {
        let center = point_at(geometry, ellipse.center())?;
        let ([x, y], [major, _]) = (ellipse.major_axis(), ellipse.radii());
        return Some([center[0] - side * x * major, center[1] - side * y * major]);
    }
    if geometry.arc(curve).is_ok() {
        return arc_middle(geometry, curve);
    }
    let (center, radius) = circular(geometry, curve)?;
    let offset = radius * FRAC_1_SQRT_2;
    Some([center[0] + side * offset, center[1] + offset])
}

/// The angle at the start of an arc, and the signed angle from there to its end.
pub(super) fn arc_span(geometry: &Sketch2D, curve: SketchEntityId) -> Option<[f64; 2]> {
    let arc = geometry.arc(curve).ok()?;
    let center = point_at(geometry, arc.center)?;
    let angle = |id| {
        let point = point_at(geometry, id)?;
        Some((point[1] - center[1]).atan2(point[0] - center[0]))
    };
    let (start, end) = (angle(arc.start)?, angle(arc.end)?);
    Some([start, turn_to(start, end, arc.counter_clockwise)])
}

/// The signed angle from `start` to `end` in one direction.
pub(super) fn turn_to(start: f64, end: f64, counter_clockwise: bool) -> f64 {
    match counter_clockwise {
        true => (end - start).rem_euclid(TAU),
        false => -(start - end).rem_euclid(TAU),
    }
}

fn arc_middle(geometry: &Sketch2D, curve: SketchEntityId) -> Option<Point> {
    let (center, radius) = circular(geometry, curve)?;
    let [start, sweep] = arc_span(geometry, curve)?;
    let (sin, cos) = (start + sweep / 2.0).sin_cos();
    Some([center[0] + radius * cos, center[1] + radius * sin])
}

/// A point, the middle of a line, or the upper right of a round curve.
pub(super) fn on_entity(geometry: &Sketch2D, id: SketchEntityId) -> Option<Point> {
    point_at(geometry, id)
        .or_else(|| on_line(geometry, id, 0.5))
        .or_else(|| on_round_curve(geometry, id, false))
}

/// A position on a line, or on an axis of an ellipse.
pub(super) fn on_axis(geometry: &Sketch2D, axis: SketchAxisOperand, part: f64) -> Option<Point> {
    match axis {
        SketchAxisOperand::Line { line } => on_line(geometry, line, part),
        SketchAxisOperand::Ellipse {
            ellipse,
            major_axis,
        } => on_ellipse_axis(geometry, ellipse, major_axis),
    }
}

pub(super) fn on_ellipse_axis(
    geometry: &Sketch2D,
    ellipse: SketchEntityId,
    major_axis: bool,
) -> Option<Point> {
    let half = half_axis(geometry, ellipse, major_axis)?;
    Some(between(half, ELLIPSE_AXIS_PART))
}

/// The center of an ellipse and one end of its major or minor axis.
pub(crate) fn half_axis(
    geometry: &Sketch2D,
    ellipse: SketchEntityId,
    major_axis: bool,
) -> Option<[Point; 2]> {
    let shape = geometry.ellipse(ellipse).ok()?;
    let center = point_at(geometry, shape.center())?;
    let ([x, y], [major, minor]) = (shape.major_axis(), shape.radii());
    let ([x, y], radius) = if major_axis {
        ([x, y], major)
    } else {
        ([-y, x], minor)
    };
    let end = [center[0] + x * radius, center[1] + y * radius];
    Some([center, end])
}
