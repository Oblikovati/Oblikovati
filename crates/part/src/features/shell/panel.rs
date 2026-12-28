// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Shell panel.
use super::SHELL_TYPE;
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

const APPROX_FIELDS: &[&str] = &[
    "allow_approximation",
    "approx_type",
    "approx_tolerance",
    "approx_percent",
];

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let directions = [
        ("Inside", "inside"),
        ("Outside", "outside"),
        ("Both", "both"),
    ];
    let mut args = json!({
        "faceRefs": input.faces("remove_faces")?,
        "thickness": input.expression("thickness")?,
        "direction": input.choice_as("direction", &directions)?,
        "faceThicknesses": overrides(input)?,
    });
    args[SHELL_TYPE] = input
        .choice_as("shell_type", &[("Sharp", "sharp"), ("Rounded", "rounded")])?
        .into();
    input.not_applicable(APPROX_FIELDS);
    Ok(PanelRequest::feature(featureargs::KIND_SHELL, args))
}

/// The faces that have the second thickness of the panel; null when the user selected none.
fn overrides(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let id = "override_faces";
    if input.picks(id)?.is_empty() {
        input.not_applicable(&["override_thickness"]);
        return Ok(Value::Null);
    }
    let faces = input.faces(id)?;
    let thickness = input.expression("override_thickness")?;
    let wall = |face: &String| json!({ "faceRef": face, "thickness": thickness });
    Ok(faces.iter().map(wall).collect())
}
