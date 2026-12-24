// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Chamfer panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let modes = [
        ("EqualDistance", "distance"),
        ("TwoDistances", "twoDistances"),
        ("DistanceAndAngle", "distanceAndAngle"),
    ];
    let mode = input.choice_as("mode", &modes)?;
    let mut args = json!({
        "edgeRefs": input.edges("edges")?,
        "distance": input.expression("distance")?,
        "chamferType": mode,
    });
    if mode != "distance"
        && let Some(face) = input.optional_pick("reference_face")?
    {
        args["referenceFace"] = json!(input.face_key("reference_face", &face)?);
    }
    match mode {
        "twoDistances" => args["distance2"] = json!(input.expression("distance2")?),
        "distanceAndAngle" => args["angle"] = json!(input.expression("angle")?),
        _ => {}
    }
    if input.toggle("partial")? {
        args["partialStart"] = json!(input.expression("partial_start")?);
        args["partialLength"] = json!(input.expression("partial_length")?);
    }
    input.not_applicable(&[
        "reference_face",
        "distance2",
        "angle",
        "partial_start",
        "partial_length",
    ]);
    Ok(PanelRequest::feature(featureargs::KIND_CHAMFER, args))
}
