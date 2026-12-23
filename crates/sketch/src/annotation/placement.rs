// SPDX-License-Identifier: GPL-2.0-only
//! A label position for a dimension that the user did not place.

use super::anchors::{between, circular, on_entity, point_at, toward};
use crate::sketch::{
    DistanceMeasure, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId,
};

type Point = [f64; 2];

/// Distance between a measured length and its label, as a part of the length.
const SIDE_PART: f64 = 0.2;
/// A round curve has its label at this many radii to the right and up from the center.
const ROUND_PART: f64 = 1.4;

/// A position beside the measured geometry; no result for geometry that has no position.
pub(super) fn default_position(sketch: &Sketch2D, id: SketchConstraintId) -> Option<Point> {
    use PlanarConstraint as R;
    let relation = &sketch
        .constraints()
        .iter()
        .find(|row| row.id == id)?
        .relation;
    match relation {
        R::Distance {
            points: [a, b],
            measure,
            ..
        } => beside([point_at(sketch, *a)?, point_at(sketch, *b)?], *measure),
        R::Offset { point, line, .. } => middle_of(sketch, [*point, *line]),
        R::Radius { curve, .. }
        | R::Diameter { curve, .. }
        | R::ArcLength { arc: curve, .. }
        | R::ArcSweep { arc: curve, .. } => outside_round(sketch, *curve),
        R::Angle { lines, .. } => middle_of(sketch, *lines),
        R::ThreePointAngle { points, .. } | R::PointAngle { points, .. } => {
            middle_of(sketch, *points)
        }
        R::TangentDistance { line, curve, .. } => middle_of(sketch, [*line, *curve]),
        R::CircleOffset { source, .. } => outside_round(sketch, *source),
        R::CornerSetback { points, .. } => point_at(sketch, points[0]),
        R::LineAngle { line: owner, .. }
        | R::EllipseRadius { ellipse: owner, .. }
        | R::EllipseMinorRadius { ellipse: owner, .. }
        | R::OffsetSplineDistance { offset: owner, .. } => on_curve(sketch, *owner),
        _ => None,
    }
}

fn beside([a, b]: [Point; 2], measure: DistanceMeasure) -> Option<Point> {
    let middle = between([a, b], 0.5);
    let length = (b[0] - a[0]).hypot(b[1] - a[1]);
    let [x, y] = match measure {
        DistanceMeasure::Horizontal => [0.0, 1.0],
        DistanceMeasure::Vertical => [1.0, 0.0],
        DistanceMeasure::Aligned => toward(a, b).map(|[x, y]| [-y, x])?,
    };
    let side = length * SIDE_PART;
    Some([middle[0] + side * x, middle[1] + side * y])
}

fn middle_of(sketch: &Sketch2D, [a, b]: [SketchEntityId; 2]) -> Option<Point> {
    Some(between([on_curve(sketch, a)?, on_curve(sketch, b)?], 0.5))
}

fn outside_round(sketch: &Sketch2D, curve: SketchEntityId) -> Option<Point> {
    let (center, radius) = circular(sketch, curve)?;
    let offset = radius * ROUND_PART;
    Some([center[0] + offset, center[1] + offset])
}

/// A spline has no closed position here, thus its first point holds the label. An offset spline has
/// no points, thus the first point of its parent holds the label.
fn on_curve(sketch: &Sketch2D, id: SketchEntityId) -> Option<Point> {
    on_entity(sketch, id).or_else(|| {
        let offset = sketch.offset_spline(id);
        let spline = sketch
            .spline(offset.map_or(id, |offset| offset.parent()))
            .ok()?;
        point_at(sketch, *spline.points().first()?)
    })
}
