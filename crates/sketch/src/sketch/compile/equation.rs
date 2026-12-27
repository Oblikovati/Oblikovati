// SPDX-License-Identifier: GPL-2.0-only
//! Planar equation selection for authored sketch constraints.

use super::{
    PlanarConstraint, PlanarEquation, Sketch2D, SketchConstraint, SketchError, angle_target,
    corner_trimmed_first, diameter_radius, length_target, line_angle_target, offset_target,
    positive_length_target, signed_length_target,
};
use crate::parameter::ParameterCollection;

pub(super) fn equation(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<PlanarEquation, SketchError> {
    if let Some(eq) = contact_or_relation_equation(sketch, constraint, parameters)? {
        return Ok(eq);
    }
    if let Some(eq) = dimensional_equation(sketch, constraint, parameters)? {
        return Ok(eq);
    }
    if let Some(eq) = alignment_or_anchor_equation(sketch, constraint)? {
        return Ok(eq);
    }
    angle_or_axis_equation(sketch, constraint, parameters)
}

fn contact_or_relation_equation(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PlanarEquation>, SketchError> {
    use PlanarConstraint as C;
    use PlanarEquation as E;
    Ok(Some(match constraint.relation {
        C::Coincident { .. } | C::Concentric { .. } => E::Coincident,
        C::PointOnCircularCurve { .. } => E::PointOnCircle,
        C::LineTangent { curve, side, .. } => line_tangent_equation(sketch, curve, side),
        C::CircularTangent { contact, .. } => E::CircleTangent(contact),
        C::TangentDistance { .. } => super::super::tangent_distance_compile::prepare_distance(
            sketch, constraint, parameters,
        )?,
        C::EqualRadius { .. } => E::EqualRadius,
        C::PointOnLine { line, .. } => point_on_line_equation(sketch, constraint, line)?,
        _ => return Ok(None),
    }))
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
        }),
        None => Ok(PlanarEquation::PointOnLine),
    }
}

fn dimensional_equation(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PlanarEquation>, SketchError> {
    if let Some(eq) = scalar_length_equation(constraint, parameters)? {
        return Ok(Some(eq));
    }
    if let Some(eq) = offset_equation(constraint, parameters)? {
        return Ok(Some(eq));
    }
    if let Some(eq) = distance_or_setback_equation(constraint, parameters)? {
        return Ok(Some(eq));
    }
    arc_dimensional_equation(sketch, constraint, parameters)
}

fn scalar_length_equation(
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PlanarEquation>, SketchError> {
    if let PlanarConstraint::OffsetSplineDistance {
        parameter,
        side,
        signed,
        ..
    } = constraint.relation
    {
        return spline_offset_equation(constraint, parameter, parameters, side, signed).map(Some);
    }
    positive_radius_equation(constraint, parameters)
}

fn positive_radius_equation(
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PlanarEquation>, SketchError> {
    use PlanarConstraint as C;
    let target = match constraint.relation {
        C::Diameter { parameter, .. } => diameter_radius(constraint, parameter, parameters)?,
        C::Radius { parameter, .. }
        | C::EllipseRadius { parameter, .. }
        | C::EllipseMinorRadius { parameter, .. } => {
            positive_length_target(constraint, parameter, parameters, "radius")?
        }
        _ => return Ok(None),
    };
    Ok(Some(positive_scalar(target)))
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

fn offset_equation(
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PlanarEquation>, SketchError> {
    if let PlanarConstraint::Offset {
        parameter,
        side,
        linear_diameter,
        ..
    } = constraint.relation
    {
        let target = offset_target(constraint, parameter, parameters, linear_diameter)?;
        return Ok(Some(PlanarEquation::Offset { target, side }));
    }
    circle_offset_equation(constraint, parameters)
}

fn circle_offset_equation(
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PlanarEquation>, SketchError> {
    let PlanarConstraint::CircleOffset {
        parameter, inward, ..
    } = constraint.relation
    else {
        return Ok(None);
    };
    let target = positive_length_target(constraint, parameter, parameters, "circle offset")?;
    Ok(Some(PlanarEquation::CircleOffset { target, inward }))
}

fn distance_or_setback_equation(
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PlanarEquation>, SketchError> {
    use PlanarConstraint as C;
    Ok(Some(match constraint.relation {
        C::CornerSetback { parameter, .. } => PlanarEquation::CornerSetback {
            target: positive_length_target(constraint, parameter, parameters, "corner setback")?,
        },
        C::Distance {
            measure, parameter, ..
        } => PlanarEquation::Distance {
            measure,
            target: length_target(constraint, parameter, parameters)?,
        },
        _ => return Ok(None),
    }))
}

fn arc_dimensional_equation(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PlanarEquation>, SketchError> {
    use PlanarConstraint as C;
    Ok(Some(match constraint.relation {
        C::ArcLength { arc, parameter } => PlanarEquation::ArcLength {
            target: positive_length_target(constraint, parameter, parameters, "arc length")?,
            counter_clockwise: sketch.arc(arc)?.counter_clockwise,
        },
        C::ArcSweep { arc, parameter } => PlanarEquation::ArcSweep {
            target: line_angle_target(constraint, parameter, parameters)?,
            counter_clockwise: sketch.arc(arc)?.counter_clockwise,
        },
        _ => return Ok(None),
    }))
}

fn alignment_or_anchor_equation(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
) -> Result<Option<PlanarEquation>, SketchError> {
    if let Some(eq) = alignment_equation(constraint) {
        return Ok(Some(eq));
    }
    anchor_or_midpoint_equation(sketch, constraint)
}

fn alignment_equation(constraint: &SketchConstraint) -> Option<PlanarEquation> {
    use PlanarConstraint as C;
    use PlanarEquation as E;
    Some(match constraint.relation {
        C::Horizontal { .. } | C::LineHorizontal { .. } => E::Coordinate(1),
        C::Vertical { .. } | C::LineVertical { .. } => E::Coordinate(0),
        C::EllipseAxisAlignment {
            major_axis,
            vertical,
            ..
        } => E::AxisAlignment {
            quarter_turn: major_axis == vertical,
        },
        _ => return None,
    })
}

fn anchor_or_midpoint_equation(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
) -> Result<Option<PlanarEquation>, SketchError> {
    use PlanarConstraint as C;
    use PlanarEquation as E;
    Ok(Some(match constraint.relation {
        C::Fix { position, .. } => E::Fix(position),
        C::FixCircle { center, radius, .. } => E::FixCircle { center, radius },
        C::Ground { ref points } => E::Ground(points.iter().map(|p| p.position).collect()),
        C::ArcMidpoint { arc, .. } => E::ArcMidpoint(sketch.arc(arc)?.counter_clockwise),
        C::Midpoint { .. } => E::Midpoint,
        _ => return Ok(None),
    }))
}

fn angle_or_axis_equation(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<PlanarEquation, SketchError> {
    if let Some(eq) = angle_equation(constraint, parameters)? {
        return Ok(eq);
    }
    if let Some(eq) = axis_equation(constraint) {
        return Ok(eq);
    }
    compound_equation(sketch, constraint)
}

fn angle_equation(
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PlanarEquation>, SketchError> {
    use PlanarConstraint as C;
    match constraint.relation {
        C::Angle {
            parameter, turn, ..
        }
        | C::ThreePointAngle {
            parameter, turn, ..
        } => angle_target(constraint, parameter, parameters)
            .map(|target| Some(PlanarEquation::Angle { target, turn })),
        C::LineAngle { parameter, .. } | C::PointAngle { parameter, .. } => {
            line_angle_target(constraint, parameter, parameters)
                .map(|target| Some(PlanarEquation::LineAngle { target }))
        }
        _ => Ok(None),
    }
}

fn axis_equation(constraint: &SketchConstraint) -> Option<PlanarEquation> {
    use super::super::axis_operand::SketchAxisOperand;
    use PlanarConstraint as C;
    Some(match constraint.relation {
        C::AxisCollinear { axes } => PlanarEquation::AxisCollinear {
            layouts: axes.map(SketchAxisOperand::layout),
        },
        C::AxisRelation {
            axes,
            perpendicular,
        } => PlanarEquation::AxisRelation {
            layouts: axes.map(SketchAxisOperand::layout),
            perpendicular,
        },
        _ => return None,
    })
}

fn compound_equation(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
) -> Result<PlanarEquation, SketchError> {
    use PlanarConstraint as C;
    match constraint.relation {
        C::Lines { lines, relation } => {
            super::super::line_residual::line_equation(sketch, lines, relation)
        }
        C::Symmetric { elements, .. } => {
            super::super::symmetric_residual::equation_for(sketch, elements)
        }
        C::Smooth { curves } => super::super::smooth::equation_for(sketch, curves),
        _ => unreachable!("all PlanarConstraint variants handled"),
    }
}
