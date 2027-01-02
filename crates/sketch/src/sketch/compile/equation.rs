// SPDX-License-Identifier: GPL-2.0-only
//! Planar equation selection for authored sketch constraints.

use super::{
    PlanarConstraint, PlanarEquation, Sketch2D, SketchConstraint, SketchError, angle_target,
    corner_trimmed_first, diameter_radius, length_target, line_angle_target, offset_target,
    positive_length_target, signed_length_target,
};
use crate::parameter::ParameterCollection;

macro_rules! dispatch_equation {
    ($sketch:expr, $constraint:expr, $parameters:expr) => {{
        use super::super::{
            axis_operand::SketchAxisOperand, line_residual, smooth, symmetric_residual,
            tangent_distance_compile,
        };
        use PlanarConstraint as C;
        use PlanarEquation as E;
        let (sketch, c, p) = ($sketch, $constraint, $parameters);
        match c.relation {
            C::Coincident { .. } | C::Concentric { .. } => Ok(E::Coincident),
            C::PointOnCircularCurve { .. } => Ok(E::PointOnCircle),
            C::LineTangent { curve, side, .. } => Ok(line_tangent_equation(sketch, curve, side)),
            C::CircularTangent { contact, .. } => Ok(E::CircleTangent(contact)),
            C::TangentDistance { .. } => tangent_distance_compile::prepare_distance(sketch, c, p),
            C::EqualRadius { .. } => Ok(E::EqualRadius),
            C::PointOnLine { line, .. } => point_on_line_equation(sketch, c, line),
            C::OffsetSplineDistance {
                parameter,
                side,
                signed,
                ..
            } => spline_offset_equation(c, parameter, p, side, signed),
            C::Diameter { parameter, .. } => diameter_radius(c, parameter, p).map(positive_scalar),
            C::Radius { parameter, .. }
            | C::EllipseRadius { parameter, .. }
            | C::EllipseMinorRadius { parameter, .. } => {
                positive_length_target(c, parameter, p, "radius").map(positive_scalar)
            }
            C::Offset {
                parameter,
                side,
                linear_diameter,
                ..
            } => offset_target(c, parameter, p, linear_diameter)
                .map(|target| E::Offset { target, side }),
            C::CircleOffset {
                parameter, inward, ..
            } => positive_length_target(c, parameter, p, "circle offset")
                .map(|target| E::CircleOffset { target, inward }),
            C::EqualOffset { opposite, .. } => Ok(E::EqualOffset { opposite }),
            C::CornerSetback { parameter, .. } => {
                positive_length_target(c, parameter, p, "corner setback")
                    .map(|target| E::CornerSetback { target })
            }
            C::Distance {
                measure, parameter, ..
            } => length_target(c, parameter, p).map(|target| E::Distance { measure, target }),
            C::ArcLength { arc, parameter } => Ok(E::ArcLength {
                target: positive_length_target(c, parameter, p, "arc length")?,
                counter_clockwise: sketch.arc(arc)?.counter_clockwise,
            }),
            C::ArcSweep { arc, parameter } => Ok(E::ArcSweep {
                target: line_angle_target(c, parameter, p)?,
                counter_clockwise: sketch.arc(arc)?.counter_clockwise,
            }),
            C::Horizontal { .. } | C::LineHorizontal { .. } => Ok(E::Coordinate(1)),
            C::Vertical { .. } | C::LineVertical { .. } => Ok(E::Coordinate(0)),
            C::EllipseAxisAlignment {
                major_axis,
                vertical,
                ..
            } => Ok(E::AxisAlignment {
                quarter_turn: major_axis == vertical,
            }),
            C::Fix { position, .. } => Ok(E::Fix(position)),
            C::FixCircle { center, radius, .. } => Ok(E::FixCircle { center, radius }),
            C::Ground { ref points } => {
                Ok(E::Ground(points.iter().map(|pt| pt.position).collect()))
            }
            C::ArcMidpoint { arc, .. } => Ok(E::ArcMidpoint(sketch.arc(arc)?.counter_clockwise)),
            C::Midpoint { .. } => Ok(E::Midpoint),
            C::Angle {
                parameter, turn, ..
            }
            | C::ThreePointAngle {
                parameter, turn, ..
            } => angle_target(c, parameter, p).map(|target| E::Angle { target, turn }),
            C::LineAngle { parameter, .. } | C::PointAngle { parameter, .. } => {
                line_angle_target(c, parameter, p).map(|target| E::LineAngle { target })
            }
            C::AxisCollinear { axes } => Ok(E::AxisCollinear {
                layouts: axes.map(SketchAxisOperand::layout),
            }),
            C::AxisRelation {
                axes,
                perpendicular,
            } => Ok(E::AxisRelation {
                layouts: axes.map(SketchAxisOperand::layout),
                perpendicular,
            }),
            C::Lines { lines, relation } => line_residual::line_equation(sketch, lines, relation),
            C::Symmetric { elements, .. } => symmetric_residual::equation_for(sketch, elements),
            C::Smooth { curves } => smooth::equation_for(sketch, curves),
        }
    }};
}

pub(super) fn equation(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<PlanarEquation, SketchError> {
    dispatch_equation!(sketch, constraint, parameters)
}

fn line_tangent_equation(
    sketch: &Sketch2D,
    curve: super::super::SketchEntityId,
    side: super::super::LineContactSide,
) -> PlanarEquation {
    if sketch.ellipse(curve).is_ok() {
        PlanarEquation::LineEllipseTangent(side)
    } else {
        PlanarEquation::LineTangent(side)
    }
}

fn point_on_line_equation(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    line: super::super::SketchEntityId,
) -> Result<PlanarEquation, SketchError> {
    match sketch.owned_relations.get(&constraint.id) {
        Some(owner) => Ok(PlanarEquation::CornerLine {
            trimmed_first: corner_trimmed_first(sketch, line, *owner)?,
            // A chamfer can go past the far end of its line, but an arc must touch the line.
            may_extend: sketch.line(*owner).is_ok(),
        }),
        None => Ok(PlanarEquation::PointOnLine),
    }
}

fn positive_scalar(target: f64) -> PlanarEquation {
    PlanarEquation::ScalarLength {
        target,
        domain: super::super::scalar_length::LengthVariableDomain::Positive,
    }
}

fn spline_offset_equation(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
    side: super::super::LineContactSide,
    signed: bool,
) -> Result<PlanarEquation, SketchError> {
    use super::super::scalar_length::LengthVariableDomain as D;
    let target = if signed {
        signed_length_target(constraint, parameter, parameters)?
    } else {
        length_target(constraint, parameter, parameters)?
    };
    let domain = D::Signed(if signed {
        super::super::LineContactSide::Left
    } else {
        side
    });
    Ok(PlanarEquation::ScalarLength { target, domain })
}
