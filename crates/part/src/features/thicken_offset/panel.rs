// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Thicken panel.
use crate::features::{
    field::NEW_SOLID,
    panel_input::{PanelInput, PanelRequest},
};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let directions = [
        ("Positive", "positive"),
        ("Negative", "negative"),
        ("Symmetric", "symmetric"),
    ];
    let outputs = [
        ("Join", "join"),
        ("Cut", "cut"),
        ("Intersect", "intersect"),
        (NEW_SOLID, "newSolid"),
        ("Surface", "surface"),
    ];
    let args = json!({
        "operation": input.choice_as("output", &outputs)?,
        "automaticFaceChain": input.toggle("automatic_face_chain")?,
        "automaticBlending": input.toggle("automatic_blending")?,
        "faceRefs": input.faces("faces")?,
        "thickness": input.expression("distance")?,
        "direction": input.choice_as("direction", &directions)?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_THICKEN, args))
}
