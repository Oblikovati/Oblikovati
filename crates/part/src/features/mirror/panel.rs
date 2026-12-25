// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Mirror panel.
use crate::{
    feature::mirror::MirrorComputeMethod as Method,
    features::{
        panel_input::{PanelInput, PanelRequest},
        pattern_args::HOST_OPTIONS,
    },
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let modes = [("Features", "features"), ("Solid", "body")];
    let mode = input.choice_as("mode", &modes)?;
    let operations = [("NewSolid", "newBody"), ("Join", "join")];
    let operation = input.choice_as("operation", &operations)?;
    let remove_original = input.toggle("remove_original")?;
    let mut args = json!({ "mode": mode, "workPlaneRef": plane(input)? });
    input.not_applicable(&["creation_method"]);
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
    args[HOST_OPTIONS] = json!(MirrorOptions {
        compute_method: compute_method(input)?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_MIRROR, args))
}

fn compute_method(input: &mut PanelInput<'_>) -> Result<Method, DomainError> {
    let choice = input.choice("creation_method")?;
    let methods = [Method::Optimized, Method::Identical, Method::Adjust];
    let found = methods.into_iter().find(|method| method.label() == choice);
    found.ok_or_else(|| input.refuse("creation_method", "Optimized, Identical, or Adjust"))
}

/// The option that the contract has no name for; the recipe stores it in this form.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct MirrorOptions {
    pub(super) compute_method: Method,
}

/// The mirror follows a plane of the part; it has no link to a face.
fn plane(input: &mut PanelInput<'_>) -> Result<String, DomainError> {
    let plane = input.plane_ref("mirror_plane")?;
    match plane.contains('/') {
        true => Ok(plane),
        false => Err(input.refuse("mirror_plane", "a work plane or an origin plane")),
    }
}
