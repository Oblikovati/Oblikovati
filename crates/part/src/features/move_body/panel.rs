// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Move Body panel.
use crate::document::PartDocument;
use crate::feature::move_body::MoveBodyOperation;
use crate::features::panel_input::{PanelInput, PanelRequest};
use crate::features::panel_values::{angle_value, length_value};
use crate::features::panel_values::{axis_values, choice_value};
use crate::features::spec::{InitialPanelValues, panel_map};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let modes = [
        ("FreeDrag", "freeDrag"),
        ("MoveAlongRay", "alongRay"),
        ("RotateAboutLine", "rotateAboutLine"),
    ];
    let step = match input.choice_as("mode", &modes)? {
        "freeDrag" => free_drag(input)?,
        "alongRay" => along_ray(input)?,
        _ => about_line(input)?,
    };
    input.not_applicable(&["dx", "dy", "dz", "axis", "distance", "angle"]);
    let args = json!({
        "bodyIndex": input.body_index("bodies")?,
        "operations": [step],
    });
    Ok(PanelRequest::feature(featureargs::KIND_MOVE_BODY, args))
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
        "dir": input.axis("axis")?.direction,
        "dist": input.expression("distance")?,
    }))
}

fn about_line(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let axis = input.axis("axis")?;
    Ok(json!({
        "type": "rotateAboutLine",
        "point": axis.origin,
        "dir": axis.direction,
        "angle": input.expression("angle")?,
    }))
}

/// The values that show one step of an existing move.
pub(super) fn shown_step(step: &MoveBodyOperation, doc: &PartDocument) -> InitialPanelValues {
    let axis_and = |origin, direction: &[f64; 3], mode, (id, value)| {
        let axis = axis_values(origin, *direction);
        panel_map([("mode", choice_value(mode)), ("axis", axis), (id, value)])
    };
    match step {
        MoveBodyOperation::Translation([x, y, z]) => panel_map([
            ("mode", choice_value("FreeDrag")),
            ("dx", length_value(x, doc)),
            ("dy", length_value(y, doc)),
            ("dz", length_value(z, doc)),
        ]),
        MoveBodyOperation::AlongRay {
            direction,
            distance,
        } => {
            let distance = ("distance", length_value(distance, doc));
            axis_and([0.0; 3], direction, "MoveAlongRay", distance)
        }
        MoveBodyOperation::Rotation {
            origin,
            direction,
            angle,
        } => {
            let origin = origin.map(|part| part.resolve(doc.parameters()).unwrap_or(f64::NAN));
            let angle = ("angle", angle_value(angle, doc));
            axis_and(origin, direction, "RotateAboutLine", angle)
        }
    }
}
