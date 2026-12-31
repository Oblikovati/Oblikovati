// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Move Body panel.
use crate::document::PartDocument;
use crate::feature::move_body::MoveBodyOperation;
use crate::features::{
    list_field::StepSpec,
    panel_input::{PanelInput, PanelRequest, PickedAxis},
    panel_values::{angle_value, choice_value, length_value, origin_axis_tag, value_text},
    spec::{InitialPanelValues, panel_map, sel_val},
};
use oblikovati_api::wire::featureargs;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

/// The moves of the feature, in the sequence in which they occur.
pub(super) const MOVES: StepSpec = StepSpec {
    add_label: "Add Move",
    fields: &[
        "mode", "dx", "dy", "dz", "axis", "reverse", "distance", "angle",
    ],
    titles: ["Move", "Value"],
    summary: step_summary,
    is_optional: false,
    lists_one: true,
};

fn step_summary(values: &InitialPanelValues) -> [String; 2] {
    let text = |id: &str, default: &str| match values.get(id) {
        Some(PanelValue::Choice(choice)) => choice.clone(),
        Some(value) => value_text(value),
        None => default.to_owned(),
    };
    let mode = text("mode", "FreeDrag");
    let size = match mode.as_str() {
        "FreeDrag" => {
            let offsets = [("dx", "10 mm"), ("dy", "0 mm"), ("dz", "0 mm")];
            offsets.map(|(id, default)| text(id, default)).join(", ")
        }
        "MoveAlongRay" => text("distance", "10 mm"),
        _ => text("angle", "90 deg"),
    };
    [mode, size]
}

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let steps = input.steps("moves", &MOVES);
    let operations = steps
        .iter()
        .map(|step| operation(&mut input.with_values(step)));
    let operations = operations.collect::<Result<Vec<_>, _>>()?;
    let args = json!({
        "bodyIndex": input.body_index("bodies")?,
        "operations": operations,
    });
    Ok(PanelRequest::feature(featureargs::KIND_MOVE_BODY, args))
}

fn operation(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let modes = [
        ("FreeDrag", "freeDrag"),
        ("MoveAlongRay", "alongRay"),
        ("RotateAboutLine", "rotateAboutLine"),
    ];
    match input.choice_as("mode", &modes)? {
        "freeDrag" => free_drag(input),
        "alongRay" => along_ray(input),
        _ => about_line(input),
    }
}

/// The axis of a step; the user can turn its direction around.
fn directed_axis(input: &mut PanelInput<'_>) -> Result<PickedAxis, DomainError> {
    let mut axis = input.axis("axis")?;
    if input.toggle("reverse")? {
        // Not a negation, because that makes -0.
        axis.direction = axis.direction.map(|part| 0.0 - part);
    }
    Ok(axis)
}

fn free_drag(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    Ok(json!({
        "type": "freeDrag",
        "x": input.expression("dx")?,
        "y": input.expression("dy")?,
        "z": input.expression("dz")?,
    }))
}

fn along_ray(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    Ok(json!({
        "type": "alongRay",
        "dir": directed_axis(input)?.direction,
        "dist": input.expression("distance")?,
    }))
}

fn about_line(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let axis = directed_axis(input)?;
    Ok(json!({
        "type": "rotateAboutLine",
        "point": axis.origin,
        "dir": axis.direction,
        "angle": input.expression("angle")?,
    }))
}

fn shown_axis_step(
    origin: [f64; 3],
    direction: [f64; 3],
    mode: &str,
    field: (&str, PanelValue),
) -> InitialPanelValues {
    let tag = origin_axis_tag(origin, direction);
    let reverse = tag.is_some_and(|(_, sign)| sign < 0.0);
    let axis = sel_val(tag.map(|(tag, _)| tag.to_owned()).into_iter().collect());
    panel_map([
        ("mode", choice_value(mode)),
        ("axis", axis),
        ("reverse", PanelValue::Toggle(reverse)),
        field,
    ])
}

/// The values that show one step of an existing move.
pub(super) fn shown_step(step: &MoveBodyOperation, doc: &PartDocument) -> InitialPanelValues {
    match step {
        MoveBodyOperation::Translation(xyz) => shown_translation_step(xyz, doc),
        MoveBodyOperation::AlongRay {
            direction,
            distance,
        } => shown_axis_step(
            [0.0; 3],
            *direction,
            "MoveAlongRay",
            ("distance", length_value(distance, doc)),
        ),
        MoveBodyOperation::Rotation {
            origin,
            direction,
            angle,
        } => shown_rotation_step(origin, *direction, angle, doc),
    }
}

fn shown_translation_step(
    [x, y, z]: &[crate::feature::work_geometry::DatumLength; 3],
    doc: &PartDocument,
) -> InitialPanelValues {
    panel_map([
        ("mode", choice_value("FreeDrag")),
        ("dx", length_value(x, doc)),
        ("dy", length_value(y, doc)),
        ("dz", length_value(z, doc)),
    ])
}

fn shown_rotation_step(
    origin: &[crate::feature::work_geometry::DatumLength; 3],
    direction: [f64; 3],
    angle: &crate::feature::work_geometry::DatumAngle,
    doc: &PartDocument,
) -> InitialPanelValues {
    let origin = origin.map(|p| p.resolve(doc.parameters()).unwrap_or(f64::NAN));
    shown_axis_step(
        origin,
        direction,
        "RotateAboutLine",
        ("angle", angle_value(angle, doc)),
    )
}
