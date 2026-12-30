// SPDX-License-Identifier: GPL-2.0-only
//! Which measured relation a contract dimension makes: the kind name and the shapes of the
//! selected entities select exactly one relation (#4308).

use super::relation_operands::{Operand, Shape, operands};
use crate::sketch::{
    DistanceMeasure,
    MeasuredDimensionOperands::{self, *},
    SeededDimensionOperands::{self, *},
    Sketch2D, SketchDimensionalConstraintCreation as Creation, SketchEntityId,
    TangentDistanceOptions,
};
use oblikovati_api::{types::*, wire::AddDimensionArgs};
use oblikovati_foundation::DomainError;

/// The relation that the request asks for.
pub(super) fn dimensional_creation(
    sketch: &Sketch2D,
    request: &AddDimensionArgs,
) -> Result<Creation, DomainError> {
    let ids = request.entities.as_deref().unwrap_or_default();
    let selected = operands(sketch, ids)?;
    let kind = DimensionConstraintKind(request.kind.clone().into());
    let measure = orientation(&request.orientation)?;
    let creation = match selected.as_slice() {
        [single] => one_operand(sketch, &kind, *single, measure),
        [first, second] => two_operands(sketch, &kind, [*first, *second], request, measure),
        [a, b, c] => three_points(&kind, [*a, *b, *c]),
        _ => None,
    };
    creation.ok_or_else(|| invalid_dimension_error(&request.kind, ids, &selected))
}

fn invalid_dimension_error(kind: &str, ids: &[u64], selected: &[Operand]) -> DomainError {
    let shapes: Vec<Shape> = selected.iter().map(|operand| operand.shape).collect();
    DomainError::Validation {
        subject: format!("sketch dimension {kind:?} of {ids:?} {shapes:?}"),
        expected: "a dimension kind that measures entities of these shapes".into(),
    }
}

fn orientation(name: &str) -> Result<DistanceMeasure, DomainError> {
    match name {
        "" | "aligned" => Ok(DistanceMeasure::Aligned),
        "horizontal" => Ok(DistanceMeasure::Horizontal),
        "vertical" => Ok(DistanceMeasure::Vertical),
        _ => Err(DomainError::Validation {
            subject: format!("dimension orientation {name:?}"),
            expected: "aligned, horizontal, vertical, or empty".into(),
        }),
    }
}

fn measured(operands: MeasuredDimensionOperands) -> Option<Creation> {
    Some(Creation::Measured(operands))
}

fn seeded(operands: SeededDimensionOperands) -> Option<Creation> {
    Some(Creation::Seeded(operands))
}

fn one_operand(
    sketch: &Sketch2D,
    kind: &DimensionConstraintKind,
    operand: Operand,
    measure: DistanceMeasure,
) -> Option<Creation> {
    let id = operand.id;
    match operand.shape {
        Shape::Line if *kind == DIM_CONSTRAINT_DISTANCE => measured(Distance {
            points: sketch.line(id).ok()?.endpoints,
            measure,
        }),
        Shape::Line if *kind == DIM_CONSTRAINT_ANGLE => seeded(LineAngle(id)),
        Shape::OffsetSpline if *kind == DIM_CONSTRAINT_OFFSET_SPLINE => {
            seeded(OffsetSpline { offset: id })
        }
        shape => one_curve_operand(kind, shape, id),
    }
}

fn one_curve_operand(
    kind: &DimensionConstraintKind,
    shape: Shape,
    id: SketchEntityId,
) -> Option<Creation> {
    match shape {
        Shape::Arc if *kind == DIM_CONSTRAINT_ARC_LENGTH => measured(ArcLength { arc: id }),
        s if s.is_circular() && *kind == DIM_CONSTRAINT_RADIUS => measured(Radius { curve: id }),
        s if s.is_circular() && *kind == DIM_CONSTRAINT_DIAMETER => {
            measured(Diameter { curve: id })
        }
        Shape::Ellipse if *kind == DIM_CONSTRAINT_ELLIPSE_RADIUS => {
            measured(EllipseRadius { ellipse: id })
        }
        Shape::Ellipse if *kind == DIM_CONSTRAINT_ELLIPSE_MINOR_RADIUS => {
            measured(EllipseMinorRadius { ellipse: id })
        }
        _ => None,
    }
}

fn two_operands(
    sketch: &Sketch2D,
    kind: &DimensionConstraintKind,
    [first, second]: [Operand; 2],
    request: &AddDimensionArgs,
    measure: DistanceMeasure,
) -> Option<Creation> {
    let ids = [first.id, second.id];
    match (first.shape, second.shape) {
        (Shape::Point, Shape::Point) if *kind == DIM_CONSTRAINT_DISTANCE => measured(Distance {
            points: ids,
            measure,
        }),
        (Shape::Line, Shape::Line) if *kind == DIM_CONSTRAINT_ANGLE => {
            line_angle_creation(sketch, ids, request)
        }
        _ => two_mixed_operands(kind, [first, second], request),
    }
}

fn two_mixed_operands(
    kind: &DimensionConstraintKind,
    [first, second]: [Operand; 2],
    request: &AddDimensionArgs,
) -> Option<Creation> {
    let ids = [first.id, second.id];
    match (first.shape, second.shape) {
        (Shape::Point, Shape::Line) if *kind == DIM_CONSTRAINT_OFFSET => seeded(Offset {
            point_line: ids,
            linear_diameter: request.linear_diameter,
        }),
        (Shape::Circle, Shape::Circle) if *kind == DIM_CONSTRAINT_OFFSET => {
            seeded(CircleOffset { circles: ids })
        }
        (Shape::Line, s) if s.is_circular() && *kind == DIM_CONSTRAINT_TANGENT_DISTANCE => {
            tangent_distance_creation(ids, request)
        }
        _ => None,
    }
}

fn line_angle_creation(
    sketch: &Sketch2D,
    ids: [SketchEntityId; 2],
    request: &AddDimensionArgs,
) -> Option<Creation> {
    seeded(if is_in_supplement(sketch, ids, request) {
        SupplementAngle(ids)
    } else {
        Angle(ids)
    })
}

fn tangent_distance_creation(
    ids: [SketchEntityId; 2],
    request: &AddDimensionArgs,
) -> Option<Creation> {
    let options = TangentDistanceOptions {
        far_side: request.far_side,
        linear_diameter: request.linear_diameter,
    };
    seeded(TangentDistance {
        line_curve: ids,
        options,
    })
}

/// The text of the angle is in the sector between one line and the other way of the second line.
/// Without a place of the text, the angle is between the directions of the two lines.
fn is_in_supplement(
    sketch: &Sketch2D,
    lines: [SketchEntityId; 2],
    request: &AddDimensionArgs,
) -> bool {
    let Some([x, y]) = request.text_point.as_deref() else {
        return false;
    };
    let ends = lines.map(|line| crate::annotation::line_ends(sketch, line));
    let [Some(first), Some(second)] = ends else {
        return false;
    };
    crate::annotation::sector_signs(first, second, [*x, *y])
        .is_some_and(|[along_first, along_second]| along_first * along_second < 0.0)
}

fn three_points(kind: &DimensionConstraintKind, operands: [Operand; 3]) -> Option<Creation> {
    let all_points = operands.iter().all(|operand| operand.shape == Shape::Point);
    if !all_points || *kind != DIM_CONSTRAINT_THREE_POINT_ANGLE {
        return None;
    }
    seeded(ThreePointAngle(operands.map(|operand| operand.id)))
}

/// A distance from exactly one centerline is a diameter: the shape turns around this axis, thus the
/// user sees the size across it (centerline-05).
pub(super) fn spans_one_axis(
    sketch: &Sketch2D,
    kind: &DimensionConstraintKind,
    selected: &[Operand],
) -> bool {
    let axes = selected.iter().filter(|operand| is_axis(sketch, **operand));
    *kind == DIM_CONSTRAINT_OFFSET && axes.count() == 1
}

fn is_axis(sketch: &Sketch2D, operand: Operand) -> bool {
    operand.shape == Shape::Line && sketch.is_centerline(operand.id).unwrap_or(false)
}

/// Parallel lines have a distance; other lines have an angle. The distance is from an end of one
/// line to the other line, and a centerline is always that other line.
pub(super) fn line_pair(
    sketch: &Sketch2D,
    first: Operand,
    second: Operand,
) -> Option<(DimensionConstraintKind, Vec<u64>)> {
    let (a, b) = (
        line_unit_dir(sketch, first.id)?,
        line_unit_dir(sketch, second.id)?,
    );
    if (a[0] * b[1] - a[1] * b[0]).abs() > crate::tolerances::DIRECTION_TOL {
        return Some((DIM_CONSTRAINT_ANGLE, vec![first.id.0, second.id.0]));
    }
    let (from, to) = if is_axis(sketch, first) && !is_axis(sketch, second) {
        (second, first)
    } else {
        (first, second)
    };
    let start = sketch.line(from.id).ok()?.endpoints[0];
    Some((DIM_CONSTRAINT_OFFSET, vec![start.0, to.id.0]))
}

fn line_unit_dir(sketch: &Sketch2D, id: SketchEntityId) -> Option<[f64; 2]> {
    let [a, b] = sketch.line(id).ok()?.endpoints;
    let (a, b) = (
        sketch.point(a).ok()?.position,
        sketch.point(b).ok()?.position,
    );
    let length = (b[0] - a[0]).hypot(b[1] - a[1]);
    Some([(b[0] - a[0]) / length, (b[1] - a[1]) / length])
}
