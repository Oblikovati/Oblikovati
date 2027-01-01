// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Thicken panel.
use crate::features::{
    field::NEW_SOLID,
    panel_input::{PanelInput, PanelRequest},
};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

const DIRECTIONS: &[(&str, &str)] = &[
    ("Positive", "positive"),
    ("Negative", "negative"),
    ("Symmetric", "symmetric"),
];
const OUTPUTS: &[(&str, &str)] = &[
    ("Join", "join"),
    ("Cut", "cut"),
    ("Intersect", "intersect"),
    (NEW_SOLID, "newSolid"),
    ("Surface", "surface"),
];

const APPROX_TYPES: &[(&str, &str)] = &[
    ("Mean", "mean"),
    ("Never too thin", "neverTooThin"),
    ("Never too thick", "neverTooThick"),
];
const APPROX_TOLERANCES: &[(&str, &str)] =
    &[("Optimized", "optimized"), ("Specified", "specified")];

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = json!({
        "operation": input.material_operation(super::OUTPUT, OUTPUTS)?,
        "automaticFaceChain": input.toggle("automatic_face_chain")?,
        "automaticBlending": input.toggle("automatic_blending")?,
        "faceRefs": input.faces("faces")?,
        "thickness": input.expression("distance")?,
        "direction": input.choice_as("direction", DIRECTIONS)?,
    });
    fill_approx_args(input, &mut args)?;
    Ok(PanelRequest::feature(featureargs::KIND_THICKEN, args))
}

fn fill_approx_args(
    input: &mut PanelInput<'_>,
    args: &mut serde_json::Value,
) -> Result<(), DomainError> {
    let allow = input.toggle("allow_approximation")?;
    args["allowApproximation"] = json!(allow);
    if !allow {
        input.not_applicable(&["approx_type", "approx_tolerance", "approx_percent"]);
        return Ok(());
    }
    args["approximationType"] = json!(input.choice_as("approx_type", APPROX_TYPES)?);
    let tol = input.choice_as("approx_tolerance", APPROX_TOLERANCES)?;
    args["approximationTolerance"] = json!(tol);
    if tol == "specified" {
        args["approximationPercent"] = json!(input.number("approx_percent")?);
    } else {
        input.not_applicable(&["approx_percent"]);
    }
    Ok(())
}
