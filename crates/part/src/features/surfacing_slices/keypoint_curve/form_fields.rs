// SPDX-License-Identifier: GPL-2.0-only
//! Representation of an arc or a circle: exact, or an approximation without weights. A circle can
//! also be some equal arcs (#4405).
use super::super::{
    achieved::{USED_SPANS, current_operation},
    panel_parts::number,
    source_args::SourceArgs,
};
use crate::{
    feature::{
        FeatureId,
        surfacing_feature::{CurveEditRecipe, KeypointForm, KeypointShape, SurfacingOperation},
    },
    features::{panel_input::PanelInput, spec::prelude::*, wire_helpers::wire_err},
    surfacing::NurbsCurve3D,
    vec3::{add, cross, normalize, scale, sub},
};
use serde_json::{Value, json};
use std::{f64::consts::TAU, ops::RangeInclusive};

pub(super) const FORM: &str = "representation";
pub(super) const FORMS: [(&str, &str); 2] = [("Exact", "exact"), ("Approximated", "approximated")];
/// The degree of a line has its own field, because its first value is different.
pub(super) const DEGREE: &str = "form_degree";
pub(super) const SPANS: &str = "spans";
const DEGREES: RangeInclusive<f64> = 2.0..=7.0;
const ARC_SPANS: RangeInclusive<f64> = 1.0..=100.0;
const CIRCLE_SPANS: RangeInclusive<f64> = 1.0..=32.0;
const MOST_SEGMENTS: u32 = 8;

/// An exact curve has its own degree and spans.
pub(crate) fn disabled(values: &InitialPanelValues) -> &'static [&'static str] {
    match values.get(FORM) {
        Some(PanelValue::Choice(form)) if form == FORMS[1].0 => &[USED_SPANS],
        _ => &[DEGREE, SPANS, USED_SPANS],
    }
}

/// Add the degree and the spans to the arguments of an approximated curve.
pub(super) fn with_form(input: &mut PanelInput<'_>, mut args: Value) -> Result<Value, DomainError> {
    if input.choice_as(FORM, &FORMS)? == FORMS[0].1 {
        input.not_applicable(&[DEGREE, SPANS]);
        return Ok(args);
    }
    args["degree"] = json!(input.count(DEGREE)?);
    args[SPANS] = json!(input.count(SPANS)?);
    Ok(args)
}

/// The form in the arguments of an arc or a circle.
pub(super) fn form_of(
    source: SourceArgs<'_>,
    shape: &KeypointShape,
) -> Result<Option<KeypointForm>, DomainError> {
    let spans = match shape {
        KeypointShape::Arc { .. } => ARC_SPANS,
        KeypointShape::Circle { .. } => CIRCLE_SPANS,
        _ => return Ok(None),
    };
    let given = |key: &str| source.args.get(key).is_some_and(|given| !given.is_null());
    if !given("degree") && !given(SPANS) {
        return Ok(None);
    }
    Ok(Some(KeypointForm {
        degree: whole(source, "degree", 6.0, DEGREES)?,
        spans: whole(source, SPANS, 1.0, spans)?,
    }))
}

fn whole(
    source: SourceArgs<'_>,
    key: &str,
    default: f64,
    range: RangeInclusive<f64>,
) -> Result<usize, DomainError> {
    let number = source.number(key, default)?;
    if number.fract() == 0.0 && range.contains(&number) {
        return Ok(number as usize);
    }
    let (first, last) = (range.start(), range.end());
    let expected = format!("a whole number from {first} to {last}");
    Err(wire_err(
        format!("{} {number}", source.label(key)),
        expected,
    ))
}

/// The spans that the curve has. The approximation can need more of them than the user wants.
pub(crate) fn show_used_spans(doc: &PartDocument, id: FeatureId, shown: &mut InitialPanelValues) {
    let is_approximated = |def: &PartFeatureDefinition| shown_form(def).contains_key(SPANS);
    let feature = doc.features().get(id);
    if !feature.is_ok_and(|feature| is_approximated(feature.definition())) {
        return;
    }
    let is_curve = |operation: &SurfacingOperation| operation_curve(operation).is_some();
    let operation = current_operation(doc, None, (id, is_curve));
    if let Some(curve) = operation.as_ref().and_then(operation_curve) {
        let spans = curve.control_points.len() - curve.degree;
        shown.insert(USED_SPANS.into(), PanelValue::Text(spans.to_string()));
    }
}

fn operation_curve(operation: &SurfacingOperation) -> Option<&NurbsCurve3D> {
    match operation {
        SurfacingOperation::Curve3D { curve, .. } => Some(curve),
        _ => None,
    }
}

pub(super) fn shown_form(def: &PartFeatureDefinition) -> InitialPanelValues {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return InitialPanelValues::new();
    };
    match surface.curve_edit_recipe() {
        Some(CurveEditRecipe::Keypoint {
            form: Some(form), ..
        }) => panel_map([
            (FORM, choice_value(FORMS[1].0)),
            (DEGREE, number(form.degree as f64)),
            (SPANS, number(form.spans as f64)),
        ]),
        Some(CurveEditRecipe::Keypoint {
            shape: KeypointShape::Arc { .. } | KeypointShape::Circle { .. },
            ..
        }) => panel_map([(FORM, choice_value(FORMS[0].0))]),
        _ => InitialPanelValues::new(),
    }
}

/// A circle of `count` equal arcs that are joined. The first one starts where the circle starts.
pub(super) fn segments(
    center: [f64; 3],
    axis: [f64; 3],
    radius: f64,
    count: u32,
) -> Result<Vec<[[f64; 3]; 3]>, String> {
    if count > MOST_SEGMENTS {
        return Err(format!("segments {count}: expected 1 to {MOST_SEGMENTS}"));
    }
    let (start, quarter) = first_spokes(center, axis, radius)?;
    // The end of the last arc is the start of the first one, to the last digit.
    let place = |half: u32| {
        let angle = TAU * f64::from(half % (2 * count)) / f64::from(2 * count);
        let (sine, cosine) = angle.sin_cos();
        add(center, add(scale(start, cosine), scale(quarter, sine)))
    };
    let arc = |part| [2 * part, 2 * part + 1, 2 * part + 2].map(place);
    Ok((0..count).map(arc).collect())
}

/// From the center to the start of the exact circle, and to its place after a quarter of a turn.
fn first_spokes(
    center: [f64; 3],
    normal: [f64; 3],
    radius: f64,
) -> Result<([f64; 3], [f64; 3]), String> {
    let circle = KeypointShape::Circle {
        center,
        normal,
        radius,
    };
    let start = sub(circle.curve()?.eval(0.0), center);
    let normal = normalize(normal, 0.0).ok_or("the axis of the circle has no direction")?;
    Ok((start, cross(normal, start)))
}

#[cfg(test)]
#[path = "form_fields_tests.rs"]
mod tests;
