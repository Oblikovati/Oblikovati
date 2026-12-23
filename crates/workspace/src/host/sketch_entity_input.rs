// SPDX-License-Identifier: GPL-2.0-only
//! The fields of `sketch.addEntity` that all entity kinds share: the sketch, the points, and the
//! reference-geometry flags.

use super::sketch::sketch_err;
use oblikovati_api::wire::{AddSketchEntityArgs, AddSketchEntityResult};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::Expression;
use oblikovati_part::PartDocument;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchEntityId};

/// Find a sketch by the index that `sketch.create` gave, or by its position in the part.
pub(super) fn resolve_sketch_id(
    doc: &PartDocument,
    raw: i64,
) -> Result<DocumentSketchId, DomainError> {
    let sketch = doc.sketches().at_wire_index(raw);
    sketch.map(|item| item.id()).map_err(sketch_err)
}

/// Change the plain numbers of `sketch.addEntity` from the length unit of the document to
/// centimetres. A pair with a wrong length stays as it is, thus the refusal shows the input.
pub(super) fn points_to_centimetres(doc: &PartDocument, args: &mut AddSketchEntityArgs) {
    let units = doc.parameters().units();
    let points = args.points.iter_mut().flatten().flatten();
    for value in points.filter(|pair| pair.len() == 2).flatten() {
        *value = units.from_preferred(*value, Dimension::Length).value;
    }
}

/// Refuse a size that uses a parameter when the entity cannot keep this parameter. The API
/// contract forbids an entity that loses it without a message.
pub(super) fn require_kept_parameters(
    doc: &PartDocument,
    args: &AddSketchEntityArgs,
) -> Result<(), DomainError> {
    let keeps_radius = args.kind == "circle" && args.variant != "threePoint";
    let sizes = [
        ("radius", if keeps_radius { "" } else { &args.radius }),
        ("width", &args.width),
        ("majorRadius", &args.major_radius),
        ("minorRadius", &args.minor_radius),
        ("distance2", &args.distance2),
    ];
    let lost = sizes
        .into_iter()
        .find(|(_, source)| refers_to_parameter(doc, source));
    let Some((field, source)) = lost else {
        return Ok(());
    };
    Err(sketch_err(format!(
        "{} {field} {source:?}: expected a length without a parameter, because only the radius of a circle keeps its parameter",
        args.kind
    )))
}

pub(super) fn refers_to_parameter(doc: &PartDocument, source: &str) -> bool {
    let parsed = Expression::parse(source.trim(), doc.parameters().units());
    parsed.is_ok_and(|expression| !expression.references().is_empty())
}

/// A size in centimetres. A number without a unit is in the length unit of the document.
pub(super) fn size_cm(doc: &PartDocument, field: &str, source: &str) -> Result<f64, DomainError> {
    let invalid = |cause: String| {
        sketch_err(format!(
            "sketch entity {field} {source:?}: expected a length: {cause}"
        ))
    };
    let value = doc.parameters().evaluate_expression(source.trim());
    let value = value.map_err(|cause| invalid(cause.to_string()))?;
    match value.dimension {
        Dimension::Length => Ok(value.value),
        Dimension::Unitless => {
            let units = doc.parameters().units();
            Ok(units.from_preferred(value.value, Dimension::Length).value)
        }
        other => Err(invalid(format!("it is a {other:?}"))),
    }
}

/// The defining points in centimetres. Expressions replace the plain coordinates.
pub(super) fn extract_points(
    doc: &PartDocument,
    args: &AddSketchEntityArgs,
) -> Result<Vec<[f64; 2]>, DomainError> {
    let expressions = args.point_exprs.as_deref().unwrap_or_default();
    if !expressions.is_empty() {
        let pairs = expressions.iter().enumerate();
        return pairs
            .map(|(index, pair)| expression_point(doc, index, pair.as_deref().unwrap_or_default()))
            .collect();
    }
    let pairs = args
        .points
        .as_deref()
        .unwrap_or_default()
        .iter()
        .enumerate();
    pairs
        .map(|(index, pair)| literal_point(index, pair.as_deref().unwrap_or_default()))
        .collect()
}

fn literal_point(index: usize, pair: &[f64]) -> Result<[f64; 2], DomainError> {
    let invalid = || {
        sketch_err(format!(
            "sketch.addEntity point {index} {pair:?}: expected two finite coordinates"
        ))
    };
    let point = <[f64; 2]>::try_from(pair).map_err(|_| invalid())?;
    if point.iter().all(|value| value.is_finite()) {
        return Ok(point);
    }
    Err(invalid())
}

fn expression_point(
    doc: &PartDocument,
    index: usize,
    pair: &[String],
) -> Result<[f64; 2], DomainError> {
    let [x, y] = pair else {
        return Err(sketch_err(format!(
            "sketch.addEntity pointExprs {index} {pair:?}: expected [x-expression, y-expression]"
        )));
    };
    Ok([length_cm(doc, x)?, length_cm(doc, y)?])
}

/// A number without a unit is in centimetres, as the API contract says for point expressions.
fn length_cm(doc: &PartDocument, source: &str) -> Result<f64, DomainError> {
    let invalid = |cause: String| {
        sketch_err(format!(
            "sketch.addEntity length expression {source:?}: expected a length: {cause}"
        ))
    };
    let value = doc.parameters().evaluate_expression(source);
    let value = value.map_err(|cause| invalid(cause.to_string()))?;
    match value.dimension {
        Dimension::Length | Dimension::Unitless => Ok(value.value),
        other => Err(invalid(format!("it is a {other:?}"))),
    }
}

/// Mark the new curves as construction geometry, and a new line as the axis of revolution.
pub(super) fn apply_reference_flags(
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
    created: &AddSketchEntityResult,
) -> Result<(), DomainError> {
    let axis = args.centerline && args.kind == "line";
    if axis {
        let line = SketchEntityId(created.entity_id);
        geom.set_line_centerline(line, true).map_err(sketch_err)?;
    }
    // A centerline is always reference geometry; a point has no construction state.
    if args.kind == "point" || !(args.construction || axis) {
        return Ok(());
    }
    let one = [created.entity_id];
    let created = created.entity_i_ds.as_deref().unwrap_or(&one);
    let curves: Vec<_> = created.iter().copied().map(SketchEntityId).collect();
    let marked = geom.set_curve_construction(&curves, true);
    marked.map(drop).map_err(sketch_err)
}
