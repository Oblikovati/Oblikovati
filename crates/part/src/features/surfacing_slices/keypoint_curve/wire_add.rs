// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Keypoint Curve.
use super::{super::source_args::SourceArgs, DEFINITIONS, KIND_KEYPOINT_CURVE, SHAPES};
use crate::{
    feature::surfacing_feature::{
        CurveEditRecipe, KeypointShape, SurfacingCurveKind, SurfacingInputRefs, SurfacingOperation,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::finalize_with_curve_recipe,
    },
};
use serde_json::Value;

pub(crate) const KEYPOINT_CURVE_ARGS: ArgTable = ArgTable {
    text: &["radius", "sweep"],
    number: &["ratio"],
    list: &["points", "axis"],
    choice: &[
        ("shape", &["line", "arc", "circle", "ellipse"]),
        ("definition", &[DEFINITIONS[0].1, DEFINITIONS[1].1]),
    ],
    ..NO_ARGS
};

/// Make an exact line, arc, circle, or ellipse.
pub(crate) fn add_keypoint_curve(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_KEYPOINT_CURVE;
    let source = SourceArgs { args, kind };
    let shape = shape(doc, source)?;
    let curve = shape.curve().map_err(|cause| wire_err(kind, cause))?;
    let operation = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::KeypointCurve,
        curve,
    };
    let recipe = Some(CurveEditRecipe::Keypoint { shape });
    finalize_with_curve_recipe(doc, kind, operation, SurfacingInputRefs::default(), recipe)
}

fn keypoint_points(source: SourceArgs<'_>) -> Result<(String, Vec<[f64; 3]>), DomainError> {
    let given = source.args.get("points").cloned().unwrap_or_default();
    let label = format!("{} {given}", source.label("points"));
    let points = serde_json::from_value(given).map_err(|cause| wire_err(&label, cause))?;
    Ok((label, points))
}

fn circle_shape(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    center: [f64; 3],
) -> Result<KeypointShape, DomainError> {
    Ok(KeypointShape::Circle {
        center,
        normal: source.vector("axis")?.unwrap_or([0.0, 0.0, 1.0]),
        radius: source.length(doc, "radius")?,
    })
}

/// The first axis of a ratio above 1 would not be the major axis.
fn axis_ratio(source: SourceArgs<'_>) -> Result<f64, DomainError> {
    let ratio = source.number("ratio", 0.5)?;
    if ratio > 0.0 && ratio <= 1.0 {
        return Ok(ratio);
    }
    let subject = format!("{} {ratio}", source.label("ratio"));
    Err(wire_err(subject, "a number above 0 and not above 1"))
}

fn ellipse_shape(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    points: [[f64; 3]; 2],
) -> Result<KeypointShape, DomainError> {
    let sweep = source.text("sweep").unwrap_or_default();
    let sweep = eval_angle_expr_rad(doc, sweep, &source.label("sweep"), 360.0)?;
    let ratio = axis_ratio(source)?;
    Ok(KeypointShape::Ellipse {
        points,
        by_ends: source.choice_or_first("definition", &DEFINITIONS)? == DEFINITIONS[1].1,
        normal: source.vector("axis")?.unwrap_or([0.0, 0.0, 1.0]),
        ratio,
        sweep: sweep.to_degrees(),
    })
}

fn shape(doc: &PartDocument, source: SourceArgs<'_>) -> Result<KeypointShape, DomainError> {
    let name = source.choice("shape", SHAPES)?;
    let (label, points) = keypoint_points(source)?;
    let only = || source.only(&["shape", "points"]);
    match (name, points.as_slice()) {
        ("line", &[start, end]) => only().map(|()| KeypointShape::Line { start, end }),
        ("arc", &[start, middle, end]) => {
            only().map(|()| KeypointShape::Arc { start, middle, end })
        }
        ("circle", &[center]) => circle_shape(doc, source, center),
        ("ellipse", &[first, second]) => ellipse_shape(doc, source, [first, second]),
        _ => {
            let msg =
                "two points for a line or an ellipse, three for an arc, or the center of a circle";
            Err(wire_err(label, msg))
        }
    }
}
