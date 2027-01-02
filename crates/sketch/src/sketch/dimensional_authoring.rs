// SPDX-License-Identifier: GPL-2.0-only
use super::{
    DistanceMeasure, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError,
    TangentDistanceOptions,
};
/// Constructor inputs separate direct scalar measurements from branches retained from current geometry.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchDimensionalConstraintCreation {
    Measured(MeasuredDimensionOperands),
    Seeded(SeededDimensionOperands),
}
/// Dimensions whose authored relation needs no geometric branch selection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MeasuredDimensionOperands {
    CornerSetback {
        points: [SketchEntityId; 3],
    },
    Distance {
        points: [SketchEntityId; 2],
        measure: DistanceMeasure,
    },
    EllipseRadius {
        ellipse: SketchEntityId,
    },
    EllipseMinorRadius {
        ellipse: SketchEntityId,
    },
    Radius {
        curve: SketchEntityId,
    },
    Diameter {
        curve: SketchEntityId,
    },
    ArcLength {
        arc: SketchEntityId,
    },
    SignedOffsetSpline {
        offset: SketchEntityId,
    },
}
/// Branch-sensitive operands; arrays name their role and retain the API operand order.
#[derive(Clone, Debug, PartialEq)]
pub enum SeededDimensionOperands {
    OffsetSpline {
        offset: SketchEntityId,
    },
    Angle([SketchEntityId; 2]),
    /// The sector between the first line and the other way of the second one.
    SupplementAngle([SketchEntityId; 2]),
    /// Direction from the first point to the second, relative to the sketch +x axis.
    PointAngle([SketchEntityId; 2]),
    /// One line's direction from the sketch +x axis.
    LineAngle(SketchEntityId),
    /// The turn an arc spans.
    ArcSweep(SketchEntityId),
    /// Vertex, first ray point, second ray point.
    ThreePointAngle([SketchEntityId; 3]),
    Offset {
        point_line: [SketchEntityId; 2],
        linear_diameter: bool,
    },
    /// The difference of the radii of two circles with one center: the source, then its offset.
    CircleOffset {
        circles: [SketchEntityId; 2],
    },
    TangentDistance {
        line_curve: [SketchEntityId; 2],
        options: TangentDistanceOptions,
    },
}
mod validation;
impl SketchDimensionalConstraintCreation {
    /// Identify the scalar category before creating its owned source.
    /// Example: `parameters.insert_scalar_expression(id, name, source, input.dimension())?`.
    pub fn dimension(&self) -> crate::quantity::Dimension {
        if matches!(
            self,
            Self::Seeded(
                SeededDimensionOperands::Angle(_)
                    | SeededDimensionOperands::SupplementAngle(_)
                    | SeededDimensionOperands::PointAngle(_)
                    | SeededDimensionOperands::LineAngle(_)
                    | SeededDimensionOperands::ArcSweep(_)
                    | SeededDimensionOperands::ThreePointAngle(_)
            )
        ) {
            return crate::quantity::Dimension::Angle;
        }
        crate::quantity::Dimension::Length
    }

    /// Require current owner coordinates before retaining a branch.
    /// Example: `if input.requires_current_seed() { /* verify the owner geometry */ }`.
    pub fn requires_current_seed(&self) -> bool {
        matches!(self, Self::Seeded(_))
    }
    /// Append using existing native validation and branch selection; identities and parameter ownership belong to the document.
    /// Example: `input.append(&mut geometry, constraint_id, parameter_id)?;` on an isolated owner candidate.
    pub fn append(
        &self,
        geometry: &mut Sketch2D,
        id: SketchConstraintId,
        parameter: u64,
    ) -> Result<(), SketchError> {
        match self {
            Self::Measured(input) => geometry.add_constraint(id, input.relation(parameter)),
            Self::Seeded(input) => input.append(geometry, id, parameter),
        }
    }
}
impl MeasuredDimensionOperands {
    fn relation(&self, parameter: u64) -> PlanarConstraint {
        use PlanarConstraint as C;
        match *self {
            Self::CornerSetback { points } => C::CornerSetback { points, parameter },
            Self::Distance { points, measure } => C::Distance {
                points,
                measure,
                parameter,
            },
            Self::EllipseRadius { ellipse } => C::EllipseRadius { ellipse, parameter },
            Self::EllipseMinorRadius { ellipse } => C::EllipseMinorRadius { ellipse, parameter },
            Self::Radius { curve } => C::Radius { curve, parameter },
            Self::Diameter { curve } => C::Diameter { curve, parameter },
            Self::ArcLength { arc } => C::ArcLength { arc, parameter },
            Self::SignedOffsetSpline { offset } => signed_offset_spline_relation(offset, parameter),
        }
    }
}

fn signed_offset_spline_relation(offset: SketchEntityId, parameter: u64) -> PlanarConstraint {
    PlanarConstraint::OffsetSplineDistance {
        offset,
        parameter,
        side: super::LineContactSide::Left,
        signed: true,
    }
}

impl SeededDimensionOperands {
    fn append(
        &self,
        geometry: &mut Sketch2D,
        id: SketchConstraintId,
        parameter: u64,
    ) -> Result<(), SketchError> {
        if let Some(relation) = self.direct_relation(parameter) {
            return geometry.add_constraint(id, relation);
        }
        self.append_seeded_branch(geometry, id, parameter)
    }

    fn append_seeded_branch(
        &self,
        geometry: &mut Sketch2D,
        id: SketchConstraintId,
        parameter: u64,
    ) -> Result<(), SketchError> {
        match *self {
            Self::OffsetSpline { offset } => {
                geometry.add_offset_spline_dimension(id, offset, parameter)
            }
            Self::Angle(lines) => geometry.add_angle(id, lines, parameter),
            Self::SupplementAngle(lines) => geometry.add_sector_angle(id, lines, true, parameter),
            Self::ThreePointAngle([v, a, b]) => {
                geometry.add_three_point_angle(id, v, [a, b], parameter)
            }
            Self::CircleOffset { circles } => geometry.add_circle_offset(id, circles, parameter),
            _ => append_offset_or_tangent(self, geometry, id, parameter),
        }
    }
}

fn append_offset_or_tangent(
    seed: &SeededDimensionOperands,
    geometry: &mut Sketch2D,
    id: SketchConstraintId,
    parameter: u64,
) -> Result<(), SketchError> {
    match *seed {
        SeededDimensionOperands::Offset {
            point_line: [p, l],
            linear_diameter,
        } => geometry.add_offset_dimension(id, p, l, parameter, linear_diameter),
        SeededDimensionOperands::TangentDistance {
            line_curve: [l, c],
            options,
        } => geometry.add_tangent_distance(id, l, c, parameter, options),
        _ => unreachable!(),
    }
}

impl SeededDimensionOperands {
    fn direct_relation(&self, parameter: u64) -> Option<PlanarConstraint> {
        Some(match *self {
            Self::PointAngle(points) => PlanarConstraint::PointAngle { points, parameter },
            Self::LineAngle(line) => PlanarConstraint::LineAngle { line, parameter },
            Self::ArcSweep(arc) => PlanarConstraint::ArcSweep { arc, parameter },
            _ => return None,
        })
    }
}
