// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Mirror panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let modes = [("Features", "features"), ("Solid", "body")];
    let mode = input.choice_as("mode", &modes)?;
    let operations = [("NewSolid", "newBody"), ("Join", "join")];
    let operation = input.choice_as("operation", &operations)?;
    let remove_original = input.toggle("remove_original")?;
    let mut args = json!({ "mode": mode, "workPlaneRef": plane(input)? });
    if mode == "body" {
        let bodies = input.bodies("sources")?;
        let keys: Vec<_> = bodies.iter().map(|key| STANDARD.encode(key)).collect();
        args["bodyKeys"] = json!(keys);
        args["operation"] = json!(operation);
        args["removeOriginal"] = json!(remove_original);
        return Ok(PanelRequest::feature(featureargs::KIND_MIRROR, args));
    }
    if operation == "join" {
        return Err(input.refuse("operation", "NewSolid for a mirror of features"));
    }
    if remove_original {
        return Err(input.refuse("remove_original", "off for a mirror of features"));
    }
    args["sourceFeatureIds"] = input.source_features("sources")?;
    Ok(PanelRequest::feature(featureargs::KIND_MIRROR, args))
}

/// The mirror follows a plane of the part; it has no link to a face.
fn plane(input: &mut PanelInput<'_>) -> Result<String, DomainError> {
    let plane = input.plane_ref("mirror_plane")?;
    match plane.contains('/') {
        true => Ok(plane),
        false => Err(input.refuse("mirror_plane", "a work plane or an origin plane")),
    }
}
