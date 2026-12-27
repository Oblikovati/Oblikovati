// SPDX-License-Identifier: GPL-2.0-only
//! The panel values that show the inputs of an existing feature.
//!
//! Each value must give the same input when `panel_input` reads it back (#4308). An input that a
//! panel cannot show gives no value; the edit then stops, and the feature does not change.
use super::{
    field::NEW_SOLID,
    spec::{expr_val, sel_val},
    wire_helpers::dto::resolve_open_or_closed_profile,
};
use crate::{
    document::PartDocument,
    feature::{
        FeatureId,
        sketch_prism::{PrismBoolean, SketchPrismSelection},
        work_geometry::{DatumAngle, DatumLength},
    },
    kernel::body_queries::hex_key,
    tolerances::DIRECTION_TOL,
    vec3::{cross, dot, norm},
};
use oblikovati_command_core::PanelValue;
use oblikovati_sketch::DocumentSketchId;

/// A length, or the name of the parameter that drives it.
pub(crate) fn length_value(length: &DatumLength, doc: &PartDocument) -> PanelValue {
    let value = length.resolve(doc.parameters()).unwrap_or(0.0);
    linked(length.parameter(), doc).unwrap_or_else(|| expr_val(value, "cm"))
}

/// An angle, or the name of the parameter that drives it.
pub(crate) fn angle_value(angle: &DatumAngle, doc: &PartDocument) -> PanelValue {
    let value = angle.resolve(doc.parameters()).unwrap_or(0.0);
    linked(angle.source().parameter(), doc).unwrap_or_else(|| expr_val(value.to_degrees(), "deg"))
}

pub(crate) fn optional_angle_value(angle: Option<&DatumAngle>, doc: &PartDocument) -> PanelValue {
    angle.map_or_else(|| expr_val(0.0, "deg"), |angle| angle_value(angle, doc))
}

/// The text that the user sees for a size.
pub(crate) fn value_text(value: &PanelValue) -> String {
    match value {
        PanelValue::Expression(text) => text.clone(),
        PanelValue::Quantity(quantity) => quantity.format_expr(),
        _ => String::new(),
    }
}

fn linked(parameter: Option<u64>, doc: &PartDocument) -> Option<PanelValue> {
    let state = doc.parameters().get(parameter?)?;
    Some(PanelValue::Expression(state.name.clone()))
}

pub(crate) fn choice_value(label: &str) -> PanelValue {
    PanelValue::Choice(label.into())
}

pub(crate) fn face_values(keys: &[Vec<u8>]) -> PanelValue {
    entity_values("face", keys)
}

pub(crate) fn edge_values(keys: &[Vec<u8>]) -> PanelValue {
    entity_values("edge", keys)
}

fn entity_values(kind: &str, keys: &[Vec<u8>]) -> PanelValue {
    let keys = keys.iter();
    sel_val(keys.map(|key| format!("{kind}:{}", hex_key(key))).collect())
}

/// Bodies by key: a feature number is not unique when one feature makes many bodies.
pub(crate) fn body_values(keys: impl IntoIterator<Item = impl AsRef<[u8]>>) -> PanelValue {
    sel_val(keys.into_iter().map(|key| hex_key(key.as_ref())).collect())
}

pub(crate) fn feature_values(features: &[FeatureId]) -> PanelValue {
    let features = features.iter();
    sel_val(features.map(|id| format!("feature:{}", id.0)).collect())
}

pub(crate) fn boolean_value(operation: Option<PrismBoolean>) -> PanelValue {
    choice_value(match operation {
        None => NEW_SOLID,
        Some(PrismBoolean::Join) => "Join",
        Some(PrismBoolean::Cut) => "Cut",
        Some(PrismBoolean::Intersect) => "Intersect",
    })
}

/// The profile of the sketch that has exactly these loops.
pub(crate) fn profile_tag(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    selection: &SketchPrismSelection,
) -> Option<String> {
    let profile = |index| resolve_open_or_closed_profile(doc, sketch, index, None, false).ok();
    let mut profiles = (0..).map_while(profile);
    let index = profiles.position(|profile| profile == *selection)?;
    Some(format!("sketch:{}/profile/{index}", sketch.0))
}

/// The origin axis on this line. The sign tells if the axis has the opposite direction.
pub(crate) fn origin_axis_tag(
    origin: [f64; 3],
    direction: [f64; 3],
) -> Option<(&'static str, f64)> {
    let axes = [
        ("origin/axis/x", [1.0, 0.0, 0.0]),
        ("origin/axis/y", [0.0, 1.0, 0.0]),
        ("origin/axis/z", [0.0, 0.0, 1.0]),
    ];
    let length = norm(direction);
    let is_on = |axis: [f64; 3]| {
        length > 0.0
            && norm(cross(axis, direction)) <= DIRECTION_TOL * length
            && norm(cross(axis, origin)) <= DIRECTION_TOL
    };
    let (tag, axis) = axes.into_iter().find(|(_, axis)| is_on(*axis))?;
    Some((tag, dot(axis, direction).signum()))
}

/// One axis selection for a line; no selection when the panel cannot name the line.
pub(crate) fn axis_values(origin: [f64; 3], direction: [f64; 3]) -> PanelValue {
    let tag = origin_axis_tag(origin, direction).filter(|(_, sign)| *sign > 0.0);
    sel_val(tag.map(|(tag, _)| tag.to_owned()).into_iter().collect())
}

/// A displacement as an axis and a signed length in cm.
pub(crate) fn step_values(step: [f64; 3]) -> (PanelValue, PanelValue) {
    match origin_axis_tag([0.0; 3], step) {
        Some((tag, sign)) => (sel_val(vec![tag.into()]), expr_val(sign * norm(step), "cm")),
        None => (sel_val(Vec::new()), expr_val(norm(step), "cm")),
    }
}
