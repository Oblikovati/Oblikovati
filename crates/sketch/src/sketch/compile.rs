// SPDX-License-Identifier: GPL-2.0-only
mod arc_radius;
mod corner;
mod equation;
use super::{
    PlanarConstraint, Sketch2D, SketchConstraint, SketchError, SketchRelationId,
    residual::{PlanarEquation, PreparedConstraint},
};
use crate::{
    parameter::{ParameterCollection, ParameterError},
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
    super::symmetric_residual::append_radius_sources(sketch, &mut prepared)?;
    super::equation_curve_solve::append_equation_curve_sources(sketch, &mut prepared)?;
    Ok(prepared)
}
fn authored_sources(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
) -> Result<(Vec<PreparedConstraint>, Vec<SketchRelationId>), SketchError> {
    let met = sketch.met_coincidences();
    sketch
        .constraints
        .iter()
        .filter(|constraint| !sketch.reference_dimensions.contains(&constraint.id))
        .filter(|constraint| !met.contains(&constraint.id))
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
    let sides = sketch.slot_inner_sides();
    for arc in &sketch.arcs {
        if arc_radius::is_redundant_slot_centerline_arc(sketch, arc)
            || arc_radius::arc_fully_grounded(sketch, arc)
        {
            continue;
        }
        let source = arc_radius::collapsed_arc_source(sketch, parameters, arc)?
            .map_or_else(|| default_arc_source(sketch, arc, &sides), Ok)?;
        prepared.sources.push(source);
        let origin = SketchRelationId::ArcCircularity(arc.id);
        prepared.origins.push(origin);
    }
    Ok(())
}

fn default_arc_source(
    sketch: &Sketch2D,
    arc: &super::SketchArc2D,
    sides: &[super::slot_side::SlotInnerSide],
) -> Result<PreparedConstraint, SketchError> {
    // The caps of a slot are equal, thus its inner side is circular when the centers of the caps
    // have one distance from the center. That is also true for the radius zero (#4430).
    let side = sides.iter().find(|side| side.arc.id == arc.id);
    let measured = side.map_or(*arc, |side| super::SketchArc2D {
        start: side.cap_centers[0],
        end: side.cap_centers[1],
        ..*arc
    });
    Ok(PreparedConstraint {
        equation: PlanarEquation::ArcCircularity,
        projection: None,
        variables: sketch.arc_columns(&measured)?,
    })
}

fn append_pattern_point_sources(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
    prepared: &mut PreparedSketch,
) -> Result<(), SketchError> {
    for link in &sketch.pattern_point_links {
        let variables = pattern_point_columns(sketch, link)?;
        let offset = resolved_pattern_point_offset(sketch, link, parameters)?;
        prepared.sources.push(PreparedConstraint {
            equation: PlanarEquation::PatternPointLink(offset),
            projection: None,
            variables,
        });
        prepared
            .origins
            .push(SketchRelationId::PatternPointLink(link.member));
    }
    Ok(())
}

fn resolved_pattern_point_offset(
    sketch: &Sketch2D,
    link: &super::SketchPatternPointLink,
    parameters: &ParameterCollection<u64>,
) -> Result<[f64; 2], SketchError> {
    match sketch
        .pattern_offsets
        .iter()
        .find(|o| o.member == link.member)
    {
        Some(offset) => super::pattern_offset::resolve_offset(offset, parameters),
        None => Ok(link.offset),
    }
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
    let equation = equation::equation(sketch, constraint, parameters)?;
    super::circular_compile::prepare_relation(sketch, &constraint.relation, equation)
}

/// Refuse a dimension whose value has no equation.
pub(super) fn require_target(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<(), SketchError> {
    prepared_source(sketch, constraint, parameters).map(|_| ())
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
    nominal_size(parameters, parameter).map_err(|cause| SketchError::Parameter {
        constraint: constraint.id,
        parameter,
        cause,
    })
}

/// The size that a dimension gives to its geometry. The evaluated size of the tolerance is for the
/// features that read the parameter; the sketch stays at the nominal size (dimension-edit-16).
///
/// # Example
/// `nominal_size(&parameters, 1)?.value` is 3.0 for "30 mm" with Upper selected.
pub(crate) fn nominal_size(
    parameters: &ParameterCollection<u64>,
    parameter: u64,
) -> Result<Quantity, ParameterError<u64>> {
    let selected = parameters.model_value(parameter)?;
    let nominal = parameters.get(parameter).and_then(|it| it.current_value());
    Ok(nominal.unwrap_or(selected))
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
