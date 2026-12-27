// SPDX-License-Identifier: GPL-2.0-only
//! Add one contract constraint or dimension to a sketch, and the contract request that a
//! constraint tool sends.

use super::{
    SketchConstraintKind, SketchConstraintSlice,
    constraint_session::TEXT_PLACE,
    dimension_measure::{chosen_measure, placed_orientation, placed_radius},
    dimension_operands::dimensional_creation,
    relation_operands::{Operand, Shape, geometric_creation, operands},
};
use crate::sketch::{
    LineRelation, MeasuredDimensionOperands, PlanarConstraint, Sketch2D, SketchConstraintId,
    SketchDimensionalConstraintCreation as Dimensional, SketchError,
    SketchGeometricConstraintCreation as Creation, SketchPoint2D, require_position,
};
use oblikovati_api::{
    types::*,
    wire::{
        AddConstraintArgs, AddDimensionArgs, METHOD_SKETCH_ADD_CONSTRAINT,
        METHOD_SKETCH_ADD_DIMENSION,
    },
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, DomainError, Quantity};
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
use std::collections::BTreeMap;

fn invalid(cause: SketchError) -> DomainError {
    cause.into_domain_error()
}

impl SketchConstraintSlice {
    /// Add the relation of `request` to `sketch` with the identity `id`.
    ///
    /// The curves keep their size when the relation allows it, for example a new tangency moves
    /// a circle and does not change its radius.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::AddConstraintArgs;
    /// use oblikovati_sketch::{Sketch2D, SketchConstraintSlice};
    /// fn parallel(sketch: &mut Sketch2D, sheet: &oblikovati_parameters::ParameterSheet) {
    ///     let entities = Some(vec![3, 6]);
    ///     let request = AddConstraintArgs { kind: "parallel".into(), entities, ..Default::default() };
    ///     SketchConstraintSlice::add_constraint(sketch, &request, 9, sheet, &[]).unwrap();
    /// }
    /// ```
    pub fn add_constraint(
        sketch: &mut Sketch2D,
        request: &AddConstraintArgs,
        id: u64,
        parameters: &ParameterSheet,
        anchors: &[SketchPoint2D],
    ) -> Result<(), DomainError> {
        let creation = geometric_creation(sketch, request)?;
        creation.validate(sketch).map_err(invalid)?;
        let mut candidate = sketch.clone();
        creation
            .append(&mut candidate, SketchConstraintId(id))
            .map_err(invalid)?;
        let preserved = keep_sizes(&candidate, &creation, parameters, anchors).map_err(invalid)?;
        *sketch = preserved.unwrap_or(candidate);
        Ok(())
    }

    /// The quantity that the dimension of `request` measures: a length or an angle.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::AddDimensionArgs;
    /// use oblikovati_sketch::{Sketch2D, SketchConstraintSlice};
    /// fn quantity(sketch: &Sketch2D, request: &AddDimensionArgs) {
    ///     println!("{:?}", SketchConstraintSlice::dimension_quantity(sketch, request));
    /// }
    /// ```
    pub fn dimension_quantity(
        sketch: &Sketch2D,
        request: &AddDimensionArgs,
    ) -> Result<Dimension, DomainError> {
        dimensional_creation(sketch, request).map(|creation| creation.dimension())
    }

    /// The current size that the dimension of `request` measures.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::AddDimensionArgs;
    /// use oblikovati_sketch::{Sketch2D, SketchConstraintSlice};
    /// fn size(sketch: &Sketch2D, request: &AddDimensionArgs) {
    ///     println!("{:?}", SketchConstraintSlice::measured_size(sketch, request));
    /// }
    /// ```
    pub fn measured_size(
        sketch: &Sketch2D,
        request: &AddDimensionArgs,
    ) -> Result<Quantity, DomainError> {
        let creation = dimensional_creation(sketch, request)?;
        sketch.measure_dimension_input(&creation).map_err(invalid)
    }

    /// Add the dimension of `request` to `sketch`, driven by `parameter`.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::AddDimensionArgs;
    /// use oblikovati_sketch::{Sketch2D, SketchConstraintSlice};
    /// fn radius(sketch: &mut Sketch2D) {
    ///     let entities = Some(vec![3]);
    ///     let request = AddDimensionArgs { kind: "radius".into(), entities, ..Default::default() };
    ///     SketchConstraintSlice::add_dimension(sketch, &request, 9, 10).unwrap();
    /// }
    /// ```
    pub fn add_dimension(
        sketch: &mut Sketch2D,
        request: &AddDimensionArgs,
        id: u64,
        parameter: u64,
    ) -> Result<(), DomainError> {
        let creation = dimensional_creation(sketch, request)?;
        creation.validate(sketch).map_err(invalid)?;
        let id = SketchConstraintId(id);
        let mut candidate = sketch.clone();
        creation
            .append(&mut candidate, id, parameter)
            .map_err(invalid)?;
        candidate
            .set_dimension_reference(id, request.driven)
            .map_err(invalid)?;
        if let Some(at) = text_position(request)? {
            candidate
                .set_dimension_text_point(id, at)
                .map_err(invalid)?;
        }
        *sketch = candidate;
        Ok(())
    }

    /// The contract method and arguments that apply this constraint to the selected entities.
    ///
    /// The shapes of the entities select the contract kind: "Equal" of two circles makes equal
    /// radii, and a dimension of a circle is its diameter.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::{Sketch2D, SketchConstraintKind, SketchConstraintSlice};
    /// fn show(sketch: &Sketch2D) {
    ///     let slice = SketchConstraintSlice::new(SketchConstraintKind::Equal);
    ///     println!("{:?}", slice.contract_request(1, &Default::default(), sketch));
    /// }
    /// ```
    pub fn contract_request(
        &self,
        sketch_index: i64,
        values: &BTreeMap<String, PanelValue>,
        sketch: &Sketch2D,
    ) -> Result<(&'static str, serde_json::Value), DomainError> {
        let mut ids = selected_ids(values)?;
        let selected = operands(sketch, &ids)?;
        if self.kind() == SketchConstraintKind::GeneralDimension {
            return dimension_request(sketch_index, values, sketch, &selected);
        }
        // The contract gives the point first, for example [point, line].
        ids.sort_by_key(|id| {
            let shape = selected.iter().find(|operand| operand.id.0 == *id);
            let axis_last = self.kind() == SketchConstraintKind::Symmetric;
            !axis_last && shape.is_none_or(|operand| operand.shape != Shape::Point)
        });
        let request = AddConstraintArgs {
            sketch_index,
            kind: contract_kind(self.kind(), &selected).0.into_owned(),
            entities: Some(ids),
            ..Default::default()
        };
        encode(METHOD_SKETCH_ADD_CONSTRAINT, &request)
    }
}

fn encode<T: serde::Serialize>(
    method: &'static str,
    request: &T,
) -> Result<(&'static str, serde_json::Value), DomainError> {
    let body = serde_json::to_value(request).map_err(|cause| DomainError::Validation {
        subject: method.into(),
        expected: format!("arguments that fit in JSON: {cause}"),
    })?;
    Ok((method, body))
}

fn text_position(request: &AddDimensionArgs) -> Result<Option<[f64; 2]>, DomainError> {
    let at = match request.text_point.as_deref().unwrap_or_default() {
        [] => return Ok(None),
        [x, y] => [*x, *y],
        other => {
            return Err(DomainError::Validation {
                subject: format!("dimension textPoint {other:?}"),
                expected: "two sketch coordinates".into(),
            });
        }
    };
    require_position(at).map_err(invalid)?;
    Ok(Some(at))
}

/// Solve with the current sizes as a preference; `None` when the relation has no preference.
fn keep_sizes(
    sketch: &Sketch2D,
    creation: &Creation,
    parameters: &ParameterSheet,
    anchors: &[SketchPoint2D],
) -> Result<Option<Sketch2D>, SketchError> {
    let options = SolveOptions::default();
    match creation {
        Creation::CircularTangent { curves } => {
            sketch.solve_preserving_circle_radii(parameters, anchors, *curves, options)
        }
        Creation::Relation(PlanarConstraint::EqualRadius { curves }) => {
            sketch.solve_preserving_equal_radius(parameters, anchors, *curves, options)
        }
        Creation::Relation(PlanarConstraint::Smooth { curves }) => {
            sketch.solve_preserving_smooth(parameters, anchors, *curves, options)
        }
        Creation::Relation(PlanarConstraint::Lines {
            lines: [_, moved],
            relation: LineRelation::Collinear,
        }) => keep_line_place(sketch, *moved, parameters, anchors),
        _ => Ok(None),
    }
}

/// A collinear line slides as little as possible.
fn keep_line_place(
    sketch: &Sketch2D,
    line: crate::sketch::SketchEntityId,
    parameters: &ParameterSheet,
    anchors: &[SketchPoint2D],
) -> Result<Option<Sketch2D>, SketchError> {
    let [first, last] = sketch.line(line)?.endpoints;
    let ends = [*sketch.point(first)?, *sketch.point(last)?];
    let solved = sketch.solve_with_point_preferences(
        parameters,
        anchors,
        &ends,
        SolveOptions::default(),
        || false,
    );
    // The normal solve reports a failure of the relation itself.
    let Ok((outcome, _)) = solved else {
        return Ok(None);
    };
    let converged = outcome.numerical().termination == SolveTermination::Converged;
    Ok(converged.then(|| outcome.into_candidate()))
}

pub(super) fn selected_ids(values: &BTreeMap<String, PanelValue>) -> Result<Vec<u64>, DomainError> {
    let Some(PanelValue::Selection(ids)) = values.get("entities") else {
        return Ok(Vec::new());
    };
    let parse = |id: &String| {
        id.trim().parse().map_err(|_| DomainError::Validation {
            subject: format!("sketch constraint entity {id:?}"),
            expected: "the number of a sketch entity".into(),
        })
    };
    ids.iter().map(parse).collect()
}

fn contract_kind(kind: SketchConstraintKind, selected: &[Operand]) -> GeometricConstraintKind {
    use SketchConstraintKind as K;
    let has = |test: fn(Shape) -> bool| selected.iter().any(|operand| test(operand.shape));
    match kind {
        K::Coincident if has(Shape::is_circular) => GEO_CONSTRAINT_POINT_ON_CIRCLE,
        K::Coincident if has(|shape| shape == Shape::Line) => GEO_CONSTRAINT_POINT_ON_LINE,
        K::Coincident => GEO_CONSTRAINT_COINCIDENT,
        K::Equal if has(Shape::is_circular) => GEO_CONSTRAINT_EQUAL_RADIUS,
        K::Equal => GEO_CONSTRAINT_EQUAL_LENGTH,
        // A line or an arc has no "fix" in the contract; "ground" holds all its points.
        K::Fix if !has(|shape| matches!(shape, Shape::Point | Shape::Circle)) => {
            GEO_CONSTRAINT_GROUND
        }
        K::Fix => GEO_CONSTRAINT_FIX,
        K::Collinear => GEO_CONSTRAINT_COLLINEAR,
        K::Concentric => GEO_CONSTRAINT_CONCENTRIC,
        K::Horizontal => GEO_CONSTRAINT_HORIZONTAL,
        K::Vertical => GEO_CONSTRAINT_VERTICAL,
        K::Parallel => GEO_CONSTRAINT_PARALLEL,
        K::Perpendicular => GEO_CONSTRAINT_PERPENDICULAR,
        K::Tangent => GEO_CONSTRAINT_TANGENT,
        K::Symmetric => GEO_CONSTRAINT_SYMMETRY,
        K::Smooth => GEO_CONSTRAINT_SMOOTH,
        K::GeneralDimension => GEO_CONSTRAINT_UNKNOWN,
    }
}

fn dimension_request(
    sketch_index: i64,
    values: &BTreeMap<String, PanelValue>,
    sketch: &Sketch2D,
    selected: &[Operand],
) -> Result<(&'static str, serde_json::Value), DomainError> {
    let (kind, entities) = dimension_kind(sketch, selected).ok_or_else(|| {
        let shapes: Vec<Shape> = selected.iter().map(|operand| operand.shape).collect();
        DomainError::Validation {
            subject: format!("sketch dimension of {shapes:?}"),
            expected: "one curve, two points, two lines, a point and a line, a line and a circle, or three points".into(),
        }
    })?;
    let shapes: Vec<Shape> = selected.iter().map(|operand| operand.shape).collect();
    let measure = chosen_measure(values, &shapes)?;
    let automatic = measure.is_none();
    let (chosen, orientation) = measure.unwrap_or_default();
    let typed = match values.get("value") {
        Some(PanelValue::Expression(raw) | PanelValue::Text(raw)) => raw.trim(),
        _ => "",
    };
    let mut request = AddDimensionArgs {
        sketch_index,
        kind: chosen.unwrap_or(kind).0.into_owned(),
        orientation,
        entities: Some(entities),
        expression: typed.into(),
        driven: matches!(values.get("driven"), Some(PanelValue::Toggle(true))),
        text_point: text_place(values)?,
        ..Default::default()
    };
    if automatic {
        request.kind = kind_at_text(sketch, selected, &request)?;
        request.orientation = orientation_at_text(sketch, &request)?.into();
    }
    if typed.is_empty() {
        request.expression = measured_expression(sketch, &request)?;
    }
    encode(METHOD_SKETCH_ADD_DIMENSION, &request)
}

/// The size that the place of the text asks for: an ellipse has two radii.
fn kind_at_text(
    sketch: &Sketch2D,
    selected: &[Operand],
    request: &AddDimensionArgs,
) -> Result<String, DomainError> {
    let place = text_position(request)?;
    let placed = match (selected, place) {
        ([single], Some(at)) if single.shape == Shape::Ellipse => {
            placed_radius(sketch, single.id, at)
        }
        _ => None,
    };
    Ok(placed.map_or_else(|| request.kind.clone(), |kind| kind.0.into_owned()))
}

/// The distance that the place of the text asks for; empty for each other size.
fn orientation_at_text(
    sketch: &Sketch2D,
    request: &AddDimensionArgs,
) -> Result<&'static str, DomainError> {
    let creation = dimensional_creation(sketch, request)?;
    let place = text_position(request)?;
    let (Dimensional::Measured(MeasuredDimensionOperands::Distance { points, .. }), Some(at)) =
        (creation, place)
    else {
        return Ok("");
    };
    let position = |id| sketch.point(id).map(|point| point.position);
    let ends = [
        position(points[0]).map_err(invalid)?,
        position(points[1]).map_err(invalid)?,
    ];
    Ok(placed_orientation(ends, at))
}

fn text_place(values: &BTreeMap<String, PanelValue>) -> Result<Option<Vec<f64>>, DomainError> {
    let Some(PanelValue::Text(place)) = values.get(TEXT_PLACE) else {
        return Ok(None);
    };
    let read: Result<Vec<f64>, _> = place.split(',').map(str::parse).collect();
    read.map(Some).map_err(|cause| DomainError::Validation {
        subject: format!("place of the dimension text {place:?}"),
        expected: format!("two sketch coordinates: {cause}"),
    })
}

/// The current size, so a dimension without a typed value does not change the sketch.
fn measured_expression(
    sketch: &Sketch2D,
    request: &AddDimensionArgs,
) -> Result<String, DomainError> {
    let size = SketchConstraintSlice::measured_size(sketch, request)?;
    let unit = if size.dimension == Dimension::Angle {
        "rad"
    } else {
        "cm"
    };
    Ok(format!("{} {unit}", size.value))
}

fn dimension_kind(
    sketch: &Sketch2D,
    selected: &[Operand],
) -> Option<(DimensionConstraintKind, Vec<u64>)> {
    let in_order = selected.iter().map(|operand| operand.id.0).collect();
    let reversed = selected.iter().rev().map(|operand| operand.id.0).collect();
    let shapes: Vec<Shape> = selected.iter().map(|operand| operand.shape).collect();
    match shapes.as_slice() {
        [Shape::Line] | [Shape::Point, Shape::Point] => Some((DIM_CONSTRAINT_DISTANCE, in_order)),
        [Shape::Circle] => Some((DIM_CONSTRAINT_DIAMETER, in_order)),
        [Shape::Arc] => Some((DIM_CONSTRAINT_RADIUS, in_order)),
        [Shape::Ellipse] => Some((DIM_CONSTRAINT_ELLIPSE_RADIUS, in_order)),
        [Shape::OffsetSpline] => Some((DIM_CONSTRAINT_OFFSET_SPLINE, in_order)),
        [Shape::Point, Shape::Line] => Some((DIM_CONSTRAINT_OFFSET, in_order)),
        [Shape::Line, Shape::Point] => Some((DIM_CONSTRAINT_OFFSET, reversed)),
        [Shape::Line, Shape::Line] => line_pair(sketch, selected[0], selected[1]),
        [Shape::Line, b] if b.is_circular() => Some((DIM_CONSTRAINT_TANGENT_DISTANCE, in_order)),
        [a, Shape::Line] if a.is_circular() => Some((DIM_CONSTRAINT_TANGENT_DISTANCE, reversed)),
        [Shape::Point, Shape::Point, Shape::Point] => {
            Some((DIM_CONSTRAINT_THREE_POINT_ANGLE, in_order))
        }
        _ => None,
    }
}

/// Parallel lines have a distance; other lines have an angle.
fn line_pair(
    sketch: &Sketch2D,
    first: Operand,
    second: Operand,
) -> Option<(DimensionConstraintKind, Vec<u64>)> {
    let direction = |operand: Operand| {
        let [a, b] = sketch.line(operand.id).ok()?.endpoints;
        let (a, b) = (
            sketch.point(a).ok()?.position,
            sketch.point(b).ok()?.position,
        );
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        Some([(b[0] - a[0]) / length, (b[1] - a[1]) / length])
    };
    let (a, b) = (direction(first)?, direction(second)?);
    let sine = (a[0] * b[1] - a[1] * b[0]).abs();
    if sine > crate::tolerances::DIRECTION_TOL {
        return Some((DIM_CONSTRAINT_ANGLE, vec![first.id.0, second.id.0]));
    }
    let start = sketch.line(first.id).ok()?.endpoints[0];
    Some((DIM_CONSTRAINT_OFFSET, vec![start.0, second.id.0]))
}
