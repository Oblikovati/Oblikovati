// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Keypoint Curve.
use super::{
    super::source_args::SourceArgs, DEFINITIONS, KIND_KEYPOINT_CURVE, LINE_AT_ANGLE,
    form_fields::form_of, line_at_angle::line_at_angle,
};
use crate::{
    feature::surfacing_feature::{
        CurveEditRecipe, KeypointShape, SurfacingCurveKind, SurfacingInputRefs, SurfacingOperation,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        spec::prelude::*,
        wire_surfacing_refs::finalize_with_curve_recipe,
    },
};
use oblikovati_api::wire::featureargs;
use serde_json::Value;

/// `lineAtAngle` makes a line; a later edit sees the two points of that line.
const WIRE_SHAPES: &[&str] = &["line", "arc", "circle", "ellipse", LINE_AT_ANGLE];
const HIGHEST_LINE_DEGREE: f64 = 3.0;
const POINTS_OF_SHAPES: &str =
    "two points for a line or an ellipse, three for an arc, or the center of a circle";

pub(crate) const KEYPOINT_CURVE_ARGS: ArgTable = ArgTable {
    choice: &[
        ("shape", WIRE_SHAPES),
        ("definition", &[DEFINITIONS[0].1, DEFINITIONS[1].1]),
    ],
    limited: &[("projected", &["false"]), ("fromCurve", &["true"])],
    ..ArgTable::of(fields_of::<featureargs::KeypointCurve>)
};

/// Make an exact line, arc, circle, or ellipse.
pub(crate) fn add_keypoint_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_KEYPOINT_CURVE;
    let source = SourceArgs { args, kind };
    let shape = given_shape(doc, eval, source)?;
    let form = form_of(source, &shape)?;
    let curve = shape.curve_in(form);
    let curve = curve.map_err(|cause| wire_err(kind, cause))?;
    let operation = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::KeypointCurve,
        curve,
    };
    let recipe = Some(CurveEditRecipe::Keypoint { shape, form });
    finalize_with_curve_recipe(doc, kind, operation, SurfacingInputRefs::default(), recipe)
}

fn given_shape(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
) -> Result<KeypointShape, DomainError> {
    match source.required("shape")? {
        LINE_AT_ANGLE => shape_at_angle(doc, eval, source),
        name => shape(doc, source, name),
    }
}

fn keypoint_points(source: SourceArgs<'_>) -> Result<(String, Vec<[f64; 3]>), DomainError> {
    let given = source.args.get("points").cloned().unwrap_or_default();
    let label = format!("{} {given}", source.label("points"));
    let points = serde_json::from_value(given).map_err(|cause| wire_err(&label, cause))?;
    Ok((label, points))
}

fn shape_at_angle(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
) -> Result<KeypointShape, DomainError> {
    source.only(&["shape", "points", "curve", "angle", "length", "degree"])?;
    let (label, points) = keypoint_points(source)?;
    match points.as_slice() {
        [start] => line_at_angle(doc, eval, source.args, *start),
        _ => Err(wire_err(label, "the start point of the line")),
    }
}

/// The number of control vertices of a line is one more than its degree.
pub(super) fn line_degree(source: SourceArgs<'_>) -> Result<usize, DomainError> {
    let degree = source.number("degree", 1.0)?;
    if degree.fract() == 0.0 && (1.0..=HIGHEST_LINE_DEGREE).contains(&degree) {
        return Ok(degree as usize);
    }
    let subject = format!("{} {degree}", source.label("degree"));
    Err(wire_err(subject, "1, 2 or 3"))
}

fn line_shape(source: SourceArgs<'_>, ends: [[f64; 3]; 2]) -> Result<KeypointShape, DomainError> {
    source.only(&["shape", "points", "degree"])?;
    let ([start, end], degree) = (ends, line_degree(source)?);
    Ok(KeypointShape::Line { start, end, degree })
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

fn shape(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    name: &str,
) -> Result<KeypointShape, DomainError> {
    let (label, points) = keypoint_points(source)?;
    let only = || source.only(&["shape", "points", "degree", "spans"]);
    match (name, points.as_slice()) {
        ("line", &[start, end]) => line_shape(source, [start, end]),
        ("arc", &[start, middle, end]) => {
            only().map(|()| KeypointShape::Arc { start, middle, end })
        }
        ("circle", &[center]) => circle_shape(doc, source, center),
        ("ellipse", &[first, second]) => ellipse_shape(doc, source, [first, second]),
        _ => Err(wire_err(label, POINTS_OF_SHAPES)),
    }
}
