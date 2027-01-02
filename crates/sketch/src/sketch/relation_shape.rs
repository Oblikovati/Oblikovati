// SPDX-License-Identifier: GPL-2.0-only
//! The contract name and the entities of an authored geometric relation.
use super::{
    LineRelation,
    PlanarConstraint::{self, *},
    SketchEntityId,
};
use oblikovati_api::types::*;

type RelationShape = (GeometricConstraintKind, Vec<SketchEntityId>);

/// The contract kind and the entities; `None` for a dimension.
pub(crate) fn relation_shape(relation: &PlanarConstraint) -> Option<RelationShape> {
    let shape = match relation {
        Ground { points } => (GEO_CONSTRAINT_GROUND, points.iter().map(|p| p.id).collect()),
        Fix { point, .. } => (GEO_CONSTRAINT_FIX, vec![*point]),
        FixCircle { circle, .. } => (GEO_CONSTRAINT_FIX, vec![*circle]),
        LineHorizontal { line } => (GEO_CONSTRAINT_HORIZONTAL, vec![*line]),
        LineVertical { line } => (GEO_CONSTRAINT_VERTICAL, vec![*line]),
        EllipseAxisAlignment {
            ellipse, vertical, ..
        } => (direction(*vertical), vec![*ellipse]),
        _ => {
            let pair = pair_shape(relation).map(|(kind, pair)| (kind, pair.to_vec()));
            return pair.or_else(|| group_shape(relation));
        }
    };
    Some(shape)
}

/// A relation of more than two entities.
fn group_shape(relation: &PlanarConstraint) -> Option<RelationShape> {
    Some(match relation {
        Symmetric { elements, axis } => (
            GEO_CONSTRAINT_SYMMETRY,
            vec![elements[0], elements[1], *axis],
        ),
        EqualOffset {
            reference, pair, ..
        } => (GEO_CONSTRAINT_OFFSET, [*reference, *pair].concat()),
        _ => return None,
    })
}

fn pair_shape(
    relation: &PlanarConstraint,
) -> Option<(GeometricConstraintKind, [SketchEntityId; 2])> {
    if let Some(pair) = point_or_line_pair_shape(relation) {
        return Some(pair);
    }
    Some(match relation {
        AxisCollinear { axes } => (GEO_CONSTRAINT_COLLINEAR, axes.map(|a| a.entity())),
        AxisRelation {
            axes,
            perpendicular,
        } => (axis_kind(*perpendicular), axes.map(|a| a.entity())),
        Concentric { curves } => (GEO_CONSTRAINT_CONCENTRIC, *curves),
        EqualRadius { curves } => (GEO_CONSTRAINT_EQUAL_RADIUS, *curves),
        LineTangent { line, curve, .. } => (GEO_CONSTRAINT_TANGENT, [*line, *curve]),
        CircularTangent { curves, .. } => (GEO_CONSTRAINT_TANGENT, *curves),
        Smooth { curves } => (GEO_CONSTRAINT_SMOOTH, *curves),
        _ => return None,
    })
}

fn point_or_line_pair_shape(
    relation: &PlanarConstraint,
) -> Option<(GeometricConstraintKind, [SketchEntityId; 2])> {
    Some(match relation {
        Coincident { points } => (GEO_CONSTRAINT_COINCIDENT, *points),
        Horizontal { points } => (GEO_CONSTRAINT_HORIZONTAL_ALIGN, *points),
        Vertical { points } => (GEO_CONSTRAINT_VERTICAL_ALIGN, *points),
        ArcMidpoint { point, arc } => (GEO_CONSTRAINT_MIDPOINT, [*point, *arc]),
        Midpoint { point, line } => (GEO_CONSTRAINT_MIDPOINT, [*point, *line]),
        PointOnLine { point, line } => (GEO_CONSTRAINT_POINT_ON_LINE, [*point, *line]),
        PointOnCircularCurve { point, curve } => (GEO_CONSTRAINT_POINT_ON_CIRCLE, [*point, *curve]),
        Lines { lines, relation } => (line_kind(*relation), *lines),
        _ => return None,
    })
}

fn axis_kind(perpendicular: bool) -> GeometricConstraintKind {
    if perpendicular {
        GEO_CONSTRAINT_PERPENDICULAR
    } else {
        GEO_CONSTRAINT_PARALLEL
    }
}

fn direction(vertical: bool) -> GeometricConstraintKind {
    if vertical {
        GEO_CONSTRAINT_VERTICAL
    } else {
        GEO_CONSTRAINT_HORIZONTAL
    }
}

fn line_kind(relation: LineRelation) -> GeometricConstraintKind {
    match relation {
        LineRelation::Parallel => GEO_CONSTRAINT_PARALLEL,
        LineRelation::Perpendicular => GEO_CONSTRAINT_PERPENDICULAR,
        LineRelation::Collinear => GEO_CONSTRAINT_COLLINEAR,
        LineRelation::EqualLength => GEO_CONSTRAINT_EQUAL_LENGTH,
    }
}
