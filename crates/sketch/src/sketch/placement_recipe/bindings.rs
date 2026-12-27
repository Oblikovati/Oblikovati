// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::sketch::{
    PlanarConstraint, SketchEntityId, SketchGeometricConstraintCreation,
    path_member::indexed_entity,
};
/// Geometric intent in the local member namespace; branches use the owned seed geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchPlacementRelation {
    LineHorizontal(usize),
    LineVertical(usize),
    Parallel([usize; 2]),
    Perpendicular([usize; 2]),
    EqualLength([usize; 2]),
    PointOnCircle { point: usize, circle: usize },
    Midpoint { point: usize, line: usize },
    ArcMidpoint { point: usize, arc: usize },
    LineTangent { line: usize, curve: usize },
    CircularTangent([usize; 2]),
}
impl SketchPlacementRelation {
    /// Resolve indexed recipe references into a concrete geometric constraint creation request.
    pub fn resolve(
        self,
        points: &[SketchEntityId],
        members: &[SketchEntityId],
    ) -> Result<SketchGeometricConstraintCreation, SketchError> {
        use crate::sketch::LineRelation as LR;
        match self {
            Self::LineHorizontal(l) => resolve_line_axis(members, l, false),
            Self::LineVertical(l) => resolve_line_axis(members, l, true),
            Self::Parallel(pair) => resolve_line_pair(members, pair, LR::Parallel),
            Self::Perpendicular(pair) => resolve_line_pair(members, pair, LR::Perpendicular),
            Self::EqualLength(pair) => resolve_line_pair(members, pair, LR::EqualLength),
            Self::LineTangent { line, curve } => resolve_line_tangent(members, line, curve),
            Self::CircularTangent(pair) => resolve_circular_tangent(members, pair),
            other => resolve_point_on_curve(other, points, members),
        }
    }
}

fn resolve_line_tangent(
    members: &[SketchEntityId],
    line: usize,
    curve: usize,
) -> Result<SketchGeometricConstraintCreation, SketchError> {
    Ok(SketchGeometricConstraintCreation::LineTangent {
        line: indexed_entity(members, line)?,
        curve: indexed_entity(members, curve)?,
    })
}

fn resolve_circular_tangent(
    members: &[SketchEntityId],
    [a, b]: [usize; 2],
) -> Result<SketchGeometricConstraintCreation, SketchError> {
    Ok(SketchGeometricConstraintCreation::CircularTangent {
        curves: [indexed_entity(members, a)?, indexed_entity(members, b)?],
    })
}

fn resolve_line_axis(
    members: &[SketchEntityId],
    index: usize,
    vertical: bool,
) -> Result<SketchGeometricConstraintCreation, SketchError> {
    let line = indexed_entity(members, index)?;
    let rel = if vertical {
        PlanarConstraint::LineVertical { line }
    } else {
        PlanarConstraint::LineHorizontal { line }
    };
    Ok(SketchGeometricConstraintCreation::Relation(rel))
}

fn resolve_line_pair(
    members: &[SketchEntityId],
    [a, b]: [usize; 2],
    relation: crate::sketch::LineRelation,
) -> Result<SketchGeometricConstraintCreation, SketchError> {
    let lines = [indexed_entity(members, a)?, indexed_entity(members, b)?];
    Ok(SketchGeometricConstraintCreation::Relation(
        PlanarConstraint::Lines { lines, relation },
    ))
}

fn resolve_point_on_curve(
    rel: SketchPlacementRelation,
    points: &[SketchEntityId],
    members: &[SketchEntityId],
) -> Result<SketchGeometricConstraintCreation, SketchError> {
    use SketchPlacementRelation as R;
    let relation = match rel {
        R::PointOnCircle { point, circle } => point_on_circle(points, members, point, circle)?,
        R::Midpoint { point, line } => midpoint_rel(points, members, point, line)?,
        R::ArcMidpoint { point, arc } => arc_midpoint_rel(points, members, point, arc)?,
        _ => unreachable!("non-point-on-curve relations handled in resolve"),
    };
    Ok(SketchGeometricConstraintCreation::Relation(relation))
}

fn point_on_circle(
    points: &[SketchEntityId],
    members: &[SketchEntityId],
    point: usize,
    circle: usize,
) -> Result<PlanarConstraint, SketchError> {
    Ok(PlanarConstraint::PointOnCircularCurve {
        point: indexed_entity(points, point)?,
        curve: indexed_entity(members, circle)?,
    })
}

fn midpoint_rel(
    points: &[SketchEntityId],
    members: &[SketchEntityId],
    point: usize,
    line: usize,
) -> Result<PlanarConstraint, SketchError> {
    Ok(PlanarConstraint::Midpoint {
        point: indexed_entity(points, point)?,
        line: indexed_entity(members, line)?,
    })
}

fn arc_midpoint_rel(
    points: &[SketchEntityId],
    members: &[SketchEntityId],
    point: usize,
    arc: usize,
) -> Result<PlanarConstraint, SketchError> {
    Ok(PlanarConstraint::ArcMidpoint {
        point: indexed_entity(points, point)?,
        arc: indexed_entity(members, arc)?,
    })
}
/// Field operands use local points/members; steering inputs change placement without a live dimension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchPlacementBinding {
    Distance([usize; 2]),
    HorizontalDistance([usize; 2]),
    VerticalDistance([usize; 2]),
    Radius(usize),
    Diameter(usize),
    SteeringAngle,
    SteeringLength,
    EllipseRadius(usize),
    ArcSweep(usize),
    LineAngle(usize),
}
