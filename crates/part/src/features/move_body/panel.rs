// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Move Body panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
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
