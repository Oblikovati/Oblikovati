// SPDX-License-Identifier: GPL-2.0-only
//! Which relation a contract constraint makes: the kind name and the shapes of the selected
//! entities select exactly one relation (#4308).

use crate::sketch::{
    LineRelation, PlanarConstraint, Sketch2D, SketchAxisOperand, SketchEntityId,
    SketchGeometricConstraintCreation as Creation,
};
use PlanarConstraint::*;
use oblikovati_api::{types::*, wire::AddConstraintArgs};
use oblikovati_foundation::DomainError;

/// The shapes that select a relation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    Point,
    Line,
    Circle,
    Arc,
    Ellipse,
    Spline,
    OffsetSpline,
    Other,
}

impl Shape {
    pub(super) fn is_circular(self) -> bool {
        matches!(self, Self::Circle | Self::Arc)
    }

    fn has_center(self) -> bool {
        self.is_circular() || self == Self::Ellipse
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Operand {
    pub id: SketchEntityId,
    pub shape: Shape,
}

pub(super) fn operand(sketch: &Sketch2D, id: u64) -> Result<Operand, DomainError> {
    let id = SketchEntityId(id);
    let kind = sketch
        .entity_kind(id)
        .map_err(|cause| cause.into_domain_error())?;
    let shape = match kind {
        kind if kind == SKETCH_ENTITY_POINT => Shape::Point,
        kind if kind == SKETCH_ENTITY_LINE => Shape::Line,
        kind if kind == SKETCH_ENTITY_CIRCLE => Shape::Circle,
        kind if kind == SKETCH_ENTITY_ARC => Shape::Arc,
        kind if kind == SKETCH_ENTITY_ELLIPSE => Shape::Ellipse,
        kind if kind == SKETCH_ENTITY_SPLINE => Shape::Spline,
        kind if kind == SKETCH_ENTITY_CONTROL_POINT_SPLINE => Shape::Spline,
        kind if kind == SKETCH_ENTITY_OFFSET_SPLINE => Shape::OffsetSpline,
        _ => Shape::Other,
    };
    Ok(Operand { id, shape })
}

pub(super) fn operands(sketch: &Sketch2D, ids: &[u64]) -> Result<Vec<Operand>, DomainError> {
    ids.iter().map(|id| operand(sketch, *id)).collect()
}

/// The relation that the request asks for.
pub(super) fn geometric_creation(
    sketch: &Sketch2D,
    request: &AddConstraintArgs,
) -> Result<Creation, DomainError> {
    let ids = request.entities.as_deref().unwrap_or_default();
    let selected = operands(sketch, ids)?;
    let kind = GeometricConstraintKind(request.kind.clone().into());
    let creation = match selected.as_slice() {
        [single] => match sketch.handle_points(single.id) {
            // The direction of a handle is the direction from its fit point to its end.
            Some(ends) => points(&kind, ends),
            None => one_operand(&kind, *single, request),
        },
        [first, second] => two_operands(&kind, *first, *second, request),
        [first, second, axis] => symmetry(&kind, *first, *second, *axis),
        [a, b, c, d] if kind == GEO_CONSTRAINT_OFFSET => equal_offset(sketch, [a, b, c, d])?,
        _ => None,
    };
    creation.ok_or_else(|| invalid_constraint_error(&request.kind, ids, &selected))
}

fn invalid_constraint_error(kind: &str, ids: &[u64], selected: &[Operand]) -> DomainError {
    let shapes: Vec<Shape> = selected.iter().map(|operand| operand.shape).collect();
    DomainError::Validation {
        subject: format!("sketch constraint {kind:?} of {ids:?} {shapes:?}"),
        expected: "a constraint kind that relates entities of these shapes".into(),
    }
}

fn relation(relation: PlanarConstraint) -> Option<Creation> {
    Some(Creation::Relation(relation))
}

fn uses_major_axis(flag: &Option<std::boxed::Box<bool>>) -> bool {
    flag.as_deref().copied().unwrap_or(true)
}

fn one_operand(
    kind: &GeometricConstraintKind,
    operand: Operand,
    request: &AddConstraintArgs,
) -> Option<Creation> {
    let id = operand.id;
    let (h, v) = (
        *kind == GEO_CONSTRAINT_HORIZONTAL,
        *kind == GEO_CONSTRAINT_VERTICAL,
    );
    match operand.shape {
        _ if *kind == GEO_CONSTRAINT_GROUND => Some(Creation::Ground { entity: id }),
        Shape::Point if *kind == GEO_CONSTRAINT_FIX => Some(Creation::Fix { point: id }),
        Shape::Circle if *kind == GEO_CONSTRAINT_FIX => Some(Creation::FixCircle { circle: id }),
        Shape::Line if h => relation(LineHorizontal { line: id }),
        Shape::Line if v => relation(LineVertical { line: id }),
        Shape::Ellipse if h || v => ellipse_alignment(id, v, request),
        _ => None,
    }
}

fn ellipse_alignment(
    ellipse: SketchEntityId,
    vertical: bool,
    request: &AddConstraintArgs,
) -> Option<Creation> {
    let major_axis = uses_major_axis(&request.use_ellipse_major_axis);
    relation(EllipseAxisAlignment {
        ellipse,
        major_axis,
        vertical,
    })
}

fn symmetry(
    kind: &GeometricConstraintKind,
    first: Operand,
    second: Operand,
    axis: Operand,
) -> Option<Creation> {
    let straight = |shape| matches!(shape, Shape::Point | Shape::Line);
    let pair = (straight(first.shape) && straight(second.shape))
        || (first.shape.is_circular() && second.shape.is_circular());
    if *kind != GEO_CONSTRAINT_SYMMETRY || axis.shape != Shape::Line || !pair {
        return None;
    }
    relation(Symmetric {
        elements: [first.id, second.id],
        axis: axis.id,
    })
}

/// A source line and its offset, and then the source and the offset that get the same distance.
fn equal_offset(
    sketch: &Sketch2D,
    selected: [&Operand; 4],
) -> Result<Option<Creation>, DomainError> {
    if selected.iter().any(|it| it.shape != Shape::Line) {
        return Ok(None);
    }
    let [source, offset, other, other_offset] = selected.map(|it| it.id);
    sketch
        .equal_offset_relation([source, offset], [other, other_offset])
        .map(relation)
        .map_err(|cause| cause.into_domain_error())
}

fn two_operands(
    kind: &GeometricConstraintKind,
    first: Operand,
    second: Operand,
    request: &AddConstraintArgs,
) -> Option<Creation> {
    if let Some(special) = special_two_operands(kind, first, second) {
        return special;
    }
    let curves = [first.id, second.id];
    match (first.shape, second.shape) {
        (Shape::Point, Shape::Point) => points(kind, curves),
        (Shape::Point, _) => point_on(kind, first.id, second),
        (Shape::Line, Shape::Line) => lines(kind, curves),
        (a, b) if a.is_circular() && b.is_circular() => equal_radius(kind, curves),
        (Shape::Ellipse, _) | (_, Shape::Ellipse) => axes(kind, first, second, request),
        _ => None,
    }
}

fn equal_radius(kind: &GeometricConstraintKind, curves: [SketchEntityId; 2]) -> Option<Creation> {
    (*kind == GEO_CONSTRAINT_EQUAL_RADIUS).then(|| relation(EqualRadius { curves }))?
}

fn special_two_operands(
    kind: &GeometricConstraintKind,
    first: Operand,
    second: Operand,
) -> Option<Option<Creation>> {
    let curves = [first.id, second.id];
    if *kind == GEO_CONSTRAINT_SMOOTH {
        return Some(
            are_smooth(first.shape, second.shape).then_some(Creation::Relation(Smooth { curves })),
        );
    }
    if *kind == GEO_CONSTRAINT_CONCENTRIC {
        let ok = first.shape.has_center() && second.shape.has_center();
        return Some(ok.then_some(Creation::Relation(Concentric { curves })));
    }
    (*kind == GEO_CONSTRAINT_TANGENT).then(|| tangent(first, second))
}

fn are_smooth(first: Shape, second: Shape) -> bool {
    let is_curve = |shape| matches!(shape, Shape::Spline | Shape::Line | Shape::Arc);
    let has_spline = first == Shape::Spline || second == Shape::Spline;
    has_spline && is_curve(first) && is_curve(second)
}

fn tangent(first: Operand, second: Operand) -> Option<Creation> {
    if first.shape.is_circular() && second.shape.is_circular() {
        let curves = [first.id, second.id];
        return Some(Creation::CircularTangent { curves });
    }
    let (line, curve) = match (first.shape, second.shape) {
        (Shape::Line, other) if other.has_center() => (first.id, second.id),
        (other, Shape::Line) if other.has_center() => (second.id, first.id),
        _ => return None,
    };
    Some(Creation::LineTangent { line, curve })
}

fn points(kind: &GeometricConstraintKind, points: [SketchEntityId; 2]) -> Option<Creation> {
    match kind {
        k if *k == GEO_CONSTRAINT_COINCIDENT => relation(Coincident { points }),
        k if *k == GEO_CONSTRAINT_HORIZONTAL || *k == GEO_CONSTRAINT_HORIZONTAL_ALIGN => {
            relation(Horizontal { points })
        }
        k if *k == GEO_CONSTRAINT_VERTICAL || *k == GEO_CONSTRAINT_VERTICAL_ALIGN => {
            relation(Vertical { points })
        }
        _ => None,
    }
}

fn point_on(
    kind: &GeometricConstraintKind,
    point: SketchEntityId,
    curve: Operand,
) -> Option<Creation> {
    let id = curve.id;
    match curve.shape {
        Shape::Line if *kind == GEO_CONSTRAINT_POINT_ON_LINE => {
            relation(PointOnLine { point, line: id })
        }
        Shape::Line if *kind == GEO_CONSTRAINT_MIDPOINT => relation(Midpoint { point, line: id }),
        Shape::Arc if *kind == GEO_CONSTRAINT_MIDPOINT => relation(ArcMidpoint { point, arc: id }),
        shape if shape.is_circular() && *kind == GEO_CONSTRAINT_POINT_ON_CIRCLE => {
            relation(PointOnCircularCurve { point, curve: id })
        }
        _ => None,
    }
}

fn lines(kind: &GeometricConstraintKind, lines: [SketchEntityId; 2]) -> Option<Creation> {
    let selected = match kind {
        k if *k == GEO_CONSTRAINT_PARALLEL => LineRelation::Parallel,
        k if *k == GEO_CONSTRAINT_PERPENDICULAR => LineRelation::Perpendicular,
        k if *k == GEO_CONSTRAINT_COLLINEAR => LineRelation::Collinear,
        k if *k == GEO_CONSTRAINT_EQUAL_LENGTH => LineRelation::EqualLength,
        _ => return None,
    };
    relation(Lines {
        lines,
        relation: selected,
    })
}

/// An ellipse relates to a line or another ellipse through its major or minor axis.
fn axes(
    kind: &GeometricConstraintKind,
    first: Operand,
    second: Operand,
    request: &AddConstraintArgs,
) -> Option<Creation> {
    let axes = [
        axis(first, uses_major_axis(&request.use_ellipse_one_major_axis))?,
        axis(second, uses_major_axis(&request.use_ellipse_two_major_axis))?,
    ];
    axis_creation(kind, axes)
}

fn axis_creation(kind: &GeometricConstraintKind, axes: [SketchAxisOperand; 2]) -> Option<Creation> {
    if *kind == GEO_CONSTRAINT_COLLINEAR {
        return relation(AxisCollinear { axes });
    }
    let perpendicular = *kind == GEO_CONSTRAINT_PERPENDICULAR;
    if !perpendicular && *kind != GEO_CONSTRAINT_PARALLEL {
        return None;
    }
    relation(AxisRelation {
        axes,
        perpendicular,
    })
}

fn axis(operand: Operand, major_axis: bool) -> Option<SketchAxisOperand> {
    match operand.shape {
        Shape::Line => Some(SketchAxisOperand::Line { line: operand.id }),
        Shape::Ellipse => Some(SketchAxisOperand::Ellipse {
            ellipse: operand.id,
            major_axis,
        }),
        _ => None,
    }
}
