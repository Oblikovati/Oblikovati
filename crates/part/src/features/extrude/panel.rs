// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Extrude panel.
use super::ends;
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, profiles) = input.profiles("profiles")?;
    let mut args = json!({
        "sketchIndex": sketch.index,
        "profileIndices": profiles,
        "operation": input.body_operation("boolean")?,
    });
    for (key, value) in ends::arguments(input)? {
        args[key] = value;
    }
    Ok(PanelRequest::feature(featureargs::KIND_EXTRUDE, args))
}
