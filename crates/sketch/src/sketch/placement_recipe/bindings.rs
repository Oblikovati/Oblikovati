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
        let member = |index| indexed_entity(members, index);
        use SketchGeometricConstraintCreation::Relation;
        Ok(match self {
            Self::LineHorizontal(line) => Relation(PlanarConstraint::LineHorizontal {
                line: member(line)?,
            }),
            Self::LineVertical(line) => Relation(PlanarConstraint::LineVertical {
                line: member(line)?,
            }),
            Self::Parallel([a, b]) => Relation(PlanarConstraint::Lines {
                lines: [member(a)?, member(b)?],
                relation: crate::sketch::LineRelation::Parallel,
            }),
            Self::Perpendicular([a, b]) => Relation(PlanarConstraint::Lines {
                lines: [member(a)?, member(b)?],
                relation: crate::sketch::LineRelation::Perpendicular,
            }),
            Self::EqualLength([a, b]) => Relation(PlanarConstraint::Lines {
                lines: [member(a)?, member(b)?],
                relation: crate::sketch::LineRelation::EqualLength,
            }),
            Self::PointOnCircle { point, circle } => {
                Relation(PlanarConstraint::PointOnCircularCurve {
                    point: indexed_entity(points, point)?,
                    curve: member(circle)?,
                })
            }
            Self::Midpoint { point, line } => Relation(PlanarConstraint::Midpoint {
                point: indexed_entity(points, point)?,
                line: member(line)?,
            }),
            Self::ArcMidpoint { point, arc } => Relation(PlanarConstraint::ArcMidpoint {
                point: indexed_entity(points, point)?,
                arc: member(arc)?,
            }),
            Self::LineTangent { line, curve } => SketchGeometricConstraintCreation::LineTangent {
                line: member(line)?,
                curve: member(curve)?,
            },
            Self::CircularTangent([a, b]) => SketchGeometricConstraintCreation::CircularTangent {
                curves: [member(a)?, member(b)?],
            },
        })
    }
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
