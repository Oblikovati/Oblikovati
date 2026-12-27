// SPDX-License-Identifier: GPL-2.0-only
//! A label position for a dimension that the user did not place.

use super::anchors::{between, circular, line_ends, on_entity, point_at, toward};
use super::dimension_line::sector;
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
    let mut rows = sketch.constraints().iter();
    let relation = &rows.find(|row| row.id == id)?.relation;
    default_linear_position(sketch, relation).or_else(|| default_curve_position(sketch, relation))
}

fn default_linear_position(sketch: &Sketch2D, relation: &PlanarConstraint) -> Option<Point> {
    use PlanarConstraint as R;
    match relation {
        R::Distance {
            points: [a, b],
            measure,
            ..
        } => beside([point_at(sketch, *a)?, point_at(sketch, *b)?], *measure),
        R::Offset { point, line, .. } => middle_of(sketch, [*point, *line]),
        R::Angle {
            lines, supplement, ..
        } => in_angle(sketch, *lines, *supplement),
        R::ThreePointAngle { points, .. } | R::PointAngle { points, .. } => {
            middle_of(sketch, *points)
        }
        R::TangentDistance { line, curve, .. } => middle_of(sketch, [*line, *curve]),
        _ => None,
    }
}

fn default_curve_position(sketch: &Sketch2D, relation: &PlanarConstraint) -> Option<Point> {
    use PlanarConstraint as R;
    match relation {
        R::Radius { curve, .. }
        | R::Diameter { curve, .. }
        | R::ArcLength { arc: curve, .. }
        | R::ArcSweep { arc: curve, .. }
        | R::CircleOffset { source: curve, .. } => outside_round(sketch, *curve),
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

/// The label is between the two directions of the measured angle. The place between the lines can
/// be in the sector of the supplement, where the arc would show a different angle (#4430).
fn in_angle(sketch: &Sketch2D, lines: [SketchEntityId; 2], supplement: bool) -> Option<Point> {
    let middle = middle_of(sketch, lines)?;
    let [first, second] = [line_ends(sketch, lines[0])?, line_ends(sketch, lines[1])?];
    let Some(place) = sector(first, second, middle) else {
        return Some(middle);
    };
    if (place.signs[0] * place.signs[1] < 0.0) == supplement {
        return Some(middle);
    }
    bisect_angle_sector(first, place, supplement)
}

fn bisect_angle_sector(
    first: [Point; 2],
    place: super::dimension_line::Sector,
    supplement: bool,
) -> Option<Point> {
    let [u, v] = place.directions;
    let half = between(first, 0.5);
    let arm = [half[0] - place.corner[0], half[1] - place.corner[1]];
    let side = if arm[0] * u[0] + arm[1] * u[1] < 0.0 {
        -1.0
    } else {
        1.0
    };
    let other = if supplement { -side } else { side };
    let way = [side * u[0] + other * v[0], side * u[1] + other * v[1]];
    let [x, y] = toward([0.0; 2], way)?;
    let reach = arm[0].hypot(arm[1]).max(place.reach);
    Some([place.corner[0] + x * reach, place.corner[1] + y * reach])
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
