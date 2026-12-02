// SPDX-License-Identifier: GPL-2.0-only
mod arc_radius;
mod corner;
use super::{
    PlanarConstraint, Sketch2D, SketchConstraint, SketchError, SketchRelationId,
    residual::{PlanarEquation, PreparedConstraint},
};
use crate::{
    parameter::ParameterCollection,
    quantity::{Dimension, Quantity},
};
use corner::{corner_tangent_source, corner_trimmed_first};

pub(super) struct PreparedSketch {
    pub values: Vec<f64>,
    pub origins: Vec<SketchRelationId>,
    pub sources: Vec<PreparedConstraint>,
    pub parameter_dependencies: Vec<u64>,
}
pub(super) fn prepare(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
) -> Result<PreparedSketch, SketchError> {
    sketch.validate_pattern_parameters(parameters)?;
    let (sources, origins) = authored_sources(sketch, parameters)?;
    let mut prepared = PreparedSketch {
        origins,
        sources,
        values: sketch.variable_values(),
        parameter_dependencies: sketch.parameter_dependencies(),
    };
    append_arc_sources(sketch, parameters, &mut prepared)?;
    append_pattern_point_sources(sketch, parameters, &mut prepared)?;
    append_pattern_radius_sources(sketch, &mut prepared)?;
    super::equation_curve_solve::append_equation_curve_sources(sketch, &mut prepared)?;
    Ok(prepared)
}
impl Sketch2D {
    pub(crate) fn validate_driving_dimension(
        &self,
        dimension: super::SketchConstraintId,
        parameters: &ParameterCollection<u64>,
    ) -> Result<(), SketchError> {
        if self.dimension_is_reference(dimension)? {
            return Ok(());
        }
        let constraint = self
            .constraints
            .iter()
            .find(|item| item.id == dimension)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "dimension {dimension:?}: expected an existing constraint"
                ))
            })?;
        prepared_source(self, constraint, parameters).map(|_| ())
    }
}
fn authored_sources(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
) -> Result<(Vec<PreparedConstraint>, Vec<SketchRelationId>), SketchError> {
    sketch
        .constraints
        .iter()
        .filter(|constraint| !sketch.reference_dimensions.contains(&constraint.id))
        .map(|constraint| {
            Ok((
                prepared_source(sketch, constraint, parameters)?,
                SketchRelationId::Authored(constraint.id),
            ))
        })
        .collect::<Result<Vec<_>, SketchError>>()
        .map(|sources| sources.into_iter().unzip())
}
fn append_arc_sources(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
    prepared: &mut PreparedSketch,
) -> Result<(), SketchError> {
    for arc in &sketch.arcs {
        if arc_radius::is_redundant_slot_centerline_arc(sketch, arc)
            || arc_radius::arc_fully_grounded(sketch, arc)
        {
            continue;
        }
        let source = match arc_radius::collapsed_arc_source(sketch, parameters, arc)? {
            Some(collapsed) => collapsed,
            None => PreparedConstraint {
                equation: PlanarEquation::ArcCircularity,
                projection: None,
                variables: sketch.arc_columns(arc)?,
            },
        };
        prepared.sources.push(source);
        prepared
            .origins
            .push(SketchRelationId::ArcCircularity(arc.id));
    }
    Ok(())
}

fn append_pattern_point_sources(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
    prepared: &mut PreparedSketch,
) -> Result<(), SketchError> {
    for link in &sketch.pattern_point_links {
        let variables = pattern_point_columns(sketch, link)?;
        prepared.sources.push(PreparedConstraint {
            equation: PlanarEquation::PatternPointLink(
                match sketch
                    .pattern_offsets
                    .iter()
                    .find(|offset| offset.member == link.member)
                {
                    Some(offset) => super::pattern_offset::resolve_offset(offset, parameters)?,
                    None => link.offset,
                },
            ),
            projection: None,
            variables,
        });
        prepared
            .origins
            .push(SketchRelationId::PatternPointLink(link.member));
    }
    Ok(())
}

fn append_pattern_radius_sources(
    sketch: &Sketch2D,
    prepared: &mut PreparedSketch,
) -> Result<(), SketchError> {
    for link in &sketch.pattern_radius_links {
        let variables = pattern_radius_columns(sketch, link)?;
        prepared.sources.push(PreparedConstraint {
            equation: PlanarEquation::EqualRadius,
            projection: None,
            variables,
        });
        prepared
            .origins
            .push(SketchRelationId::PatternRadiusLink(link.member));
    }
    Ok(())
}

pub(super) fn pattern_point_columns(
    sketch: &Sketch2D,
    link: &super::SketchPatternPointLink,
) -> Result<Vec<usize>, SketchError> {
    sketch
        .point_variables(&[link.source, link.member])
        .into_iter()
        .map(|variable| sketch.variable_column(variable))
        .collect()
}
pub(super) fn pattern_radius_columns(
    sketch: &Sketch2D,
    link: &super::SketchPatternRadiusLink,
) -> Result<Vec<usize>, SketchError> {
    [link.source, link.member]
        .into_iter()
        .map(|circle| sketch.variable_column(super::variables::SketchVariable::Radius(circle)))
        .collect()
}
fn prepared_source(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<PreparedConstraint, SketchError> {
    if let Some(source) = corner_tangent_source(sketch, constraint)? {
        return Ok(source);
    }
    if let Some(source) = arc_radius::arc_radius_source(sketch, constraint, parameters)? {
        return Ok(source);
    }
    let equation = equation(sketch, constraint, parameters)?;
    super::circular_compile::prepare_relation(sketch, &constraint.relation, equation)
}

fn equation(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<PlanarEquation, SketchError> {
    Ok(match constraint.relation {
        PlanarConstraint::Coincident { .. } | PlanarConstraint::Concentric { .. } => {
            PlanarEquation::Coincident
        }
        PlanarConstraint::PointOnCircularCurve { .. } => PlanarEquation::PointOnCircle,
        PlanarConstraint::LineTangent { curve, side, .. } if sketch.ellipse(curve).is_ok() => {
            PlanarEquation::LineEllipseTangent(side)
        }
        PlanarConstraint::LineTangent { side, .. } => PlanarEquation::LineTangent(side),
        PlanarConstraint::CircularTangent { contact, .. } => PlanarEquation::CircleTangent(contact),
        PlanarConstraint::TangentDistance { .. } => {
            super::tangent_distance_compile::prepare_distance(sketch, constraint, parameters)?
        }
        PlanarConstraint::Offset {
            parameter,
            side,
            linear_diameter,
            ..
        } => PlanarEquation::Offset {
            target: offset_target(constraint, parameter, parameters, linear_diameter)?,
            side,
        },
        PlanarConstraint::CornerSetback { parameter, .. } => PlanarEquation::CornerSetback {
            target: positive_length_target(constraint, parameter, parameters, "corner setback")?,
        },
        PlanarConstraint::OffsetSplineDistance {
            parameter,
            side,
            signed,
            ..
        } => PlanarEquation::ScalarLength {
            target: if signed {
                signed_length_target(constraint, parameter, parameters)?
            } else {
                length_target(constraint, parameter, parameters)?
            },
            domain: super::scalar_length::LengthVariableDomain::Signed(if signed {
                super::LineContactSide::Left
            } else {
                side
            }),
        },
        PlanarConstraint::CircleOffset {
            parameter, inward, ..
        } => PlanarEquation::CircleOffset {
            target: positive_length_target(constraint, parameter, parameters, "circle offset")?,
            inward,
        },
        PlanarConstraint::EqualRadius { .. } => PlanarEquation::EqualRadius,
        PlanarConstraint::Diameter { parameter, .. } => PlanarEquation::ScalarLength {
            target: diameter_radius(constraint, parameter, parameters)?,
            domain: super::scalar_length::LengthVariableDomain::Positive,
        },
        PlanarConstraint::ArcLength { arc, parameter } => PlanarEquation::ArcLength {
            target: positive_length_target(constraint, parameter, parameters, "arc length")?,
            counter_clockwise: sketch.arc(arc)?.counter_clockwise,
        },
        PlanarConstraint::ArcSweep { arc, parameter } => PlanarEquation::ArcSweep {
            target: line_angle_target(constraint, parameter, parameters)?,
            counter_clockwise: sketch.arc(arc)?.counter_clockwise,
        },
        PlanarConstraint::Radius { parameter, .. }
        | PlanarConstraint::EllipseRadius { parameter, .. }
        | PlanarConstraint::EllipseMinorRadius { parameter, .. } => PlanarEquation::ScalarLength {
            target: positive_length_target(constraint, parameter, parameters, "radius")?,
            domain: super::scalar_length::LengthVariableDomain::Positive,
        },
        PlanarConstraint::Horizontal { .. } | PlanarConstraint::LineHorizontal { .. } => {
            PlanarEquation::Coordinate(1)
        }
        PlanarConstraint::Vertical { .. } | PlanarConstraint::LineVertical { .. } => {
            PlanarEquation::Coordinate(0)
        }
        PlanarConstraint::EllipseAxisAlignment {
            major_axis,
            vertical,
            ..
        } => PlanarEquation::AxisAlignment {
            quarter_turn: major_axis == vertical,
        },
        PlanarConstraint::Fix { position, .. } => PlanarEquation::Fix(position),
        PlanarConstraint::FixCircle { center, radius, .. } => {
            PlanarEquation::FixCircle { center, radius }
        }
        PlanarConstraint::Ground { ref points } => {
            PlanarEquation::Ground(points.iter().map(|point| point.position).collect())
        }
        PlanarConstraint::ArcMidpoint { arc, .. } => {
            PlanarEquation::ArcMidpoint(sketch.arc(arc)?.counter_clockwise)
        }
        PlanarConstraint::Midpoint { .. } => PlanarEquation::Midpoint,
        PlanarConstraint::PointOnLine { line, .. } => {
            match sketch.owned_relations.get(&constraint.id) {
                Some(owner) => PlanarEquation::CornerLine {
                    trimmed_first: corner_trimmed_first(sketch, line, *owner)?,
                },
                None => PlanarEquation::PointOnLine,
            }
        }
        PlanarConstraint::Angle {
            parameter, turn, ..
        }
        | PlanarConstraint::ThreePointAngle {
            parameter, turn, ..
        } => PlanarEquation::Angle {
            target: angle_target(constraint, parameter, parameters)?,
            turn,
        },
        PlanarConstraint::LineAngle { parameter, .. }
        | PlanarConstraint::PointAngle { parameter, .. } => PlanarEquation::LineAngle {
            target: line_angle_target(constraint, parameter, parameters)?,
        },
        PlanarConstraint::AxisCollinear { axes } => PlanarEquation::AxisCollinear {
            layouts: axes.map(super::axis_operand::SketchAxisOperand::layout),
        },
        PlanarConstraint::AxisRelation {
            axes,
            perpendicular,
        } => PlanarEquation::AxisRelation {
            layouts: axes.map(super::axis_operand::SketchAxisOperand::layout),
            perpendicular,
        },
        PlanarConstraint::Lines { lines, relation } => {
            super::line_residual::line_equation(sketch, lines, relation)?
        }
        PlanarConstraint::Symmetric { elements, .. } => {
            super::symmetric_residual::equation_for(sketch, elements)?
        }
        PlanarConstraint::Smooth { curves } => super::smooth::equation_for(sketch, curves)?,
        PlanarConstraint::Distance {
            measure, parameter, ..
        } => PlanarEquation::Distance {
            measure,
            target: length_target(constraint, parameter, parameters)?,
        },
    })
}
fn signed_length_target(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
) -> Result<f64, SketchError> {
    dimensional_target(
        constraint,
        parameter,
        parameters,
        DimensionDomain {
            kind: Dimension::Length,
            minimum: f64::NEG_INFINITY,
            maximum: f64::INFINITY,
            label: "signed length",
            expected: "a healthy finite signed working-unit length",
        },
    )
}
fn length_target(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
) -> Result<f64, SketchError> {
    dimensional_target(
        constraint,
        parameter,
        parameters,
        DimensionDomain {
            kind: Dimension::Length,
            minimum: 0.0,
            maximum: f64::INFINITY,
            label: "length",
            expected: "a healthy finite nonnegative working-unit length",
        },
    )
}

pub(super) fn positive_length_target(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
    measure: &str,
) -> Result<f64, SketchError> {
    let value = length_target(constraint, parameter, parameters)?;
    if value == 0.0 {
        return Err(SketchError::Definition(format!(
            "sketch constraint {:?} {measure} parameter {parameter} value {value}: expected a strictly positive working-unit length",
            constraint.id
        )));
    }
    Ok(value)
}

pub(super) fn parameter_quantity(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
) -> Result<Quantity, SketchError> {
    parameters
        .model_value(parameter)
        .map_err(|cause| SketchError::Parameter {
            constraint: constraint.id,
            parameter,
            cause,
        })
}

fn angle_target(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
) -> Result<f64, SketchError> {
    dimensional_target(
        constraint,
        parameter,
        parameters,
        DimensionDomain {
            kind: Dimension::Angle,
            minimum: 0.0,
            maximum: std::f64::consts::PI,
            label: "angle",
            expected: "a healthy finite angular quantity in [0, pi] radians",
        },
    )
}
/// A direction is a full turn, unlike the [0, pi] between two lines; the recorded 229.88 needs it.
fn line_angle_target(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
) -> Result<f64, SketchError> {
    dimensional_target(
        constraint,
        parameter,
        parameters,
        DimensionDomain {
            kind: Dimension::Angle,
            minimum: -std::f64::consts::TAU,
            maximum: std::f64::consts::TAU,
            label: "line angle",
            expected: "a healthy finite angular quantity within one turn of the sketch x axis",
        },
    )
}
pub(super) struct DimensionDomain {
    pub kind: Dimension,
    pub minimum: f64,
    pub maximum: f64,
    pub label: &'static str,
    pub expected: &'static str,
}
pub(super) fn dimensional_target(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
    domain: DimensionDomain,
) -> Result<f64, SketchError> {
    let quantity = parameter_quantity(constraint, parameter, parameters)?;
    if quantity.dimension != domain.kind
        || !quantity.value.is_finite()
        || !(domain.minimum..=domain.maximum).contains(&quantity.value)
    {
        return Err(SketchError::Definition(format!(
            "sketch constraint {:?} {} parameter {parameter} value {quantity:?}: expected {}",
            constraint.id, domain.label, domain.expected
        )));
    }
    Ok(quantity.value)
}

pub(super) fn diameter_radius(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
) -> Result<f64, SketchError> {
    let diameter = positive_length_target(constraint, parameter, parameters, "diameter")?;
    half_dimension(
        constraint,
        parameter,
        diameter,
        "a representable positive half-diameter",
    )
}
fn offset_target(
    constraint: &SketchConstraint,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
    linear_diameter: bool,
) -> Result<f64, SketchError> {
    let value = length_target(constraint, parameter, parameters)?;
    if !linear_diameter {
        return Ok(value);
    }
    half_dimension(
        constraint,
        parameter,
        value,
        "a representable half-dimension",
    )
}
pub(super) fn half_dimension(
    constraint: &SketchConstraint,
    parameter: u64,
    value: f64,
    expected: &str,
) -> Result<f64, SketchError> {
    let half = value / 2.0;
    if value != 0.0 && half == 0.0 {
        return Err(SketchError::Definition(format!(
            "sketch constraint {:?} dimension parameter {parameter} value {value:?}: expected {expected}",
            constraint.id
        )));
    }
    Ok(half)
}
