// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Combine panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let operations = [("Join", "join"), ("Cut", "cut"), ("Intersect", "intersect")];
    let args = json!({
        "targetIndex": input.body_index("base_body")?,
        "toolIndices": input.body_indices("tool_bodies")?,
        "operation": input.choice_as("operation", &operations)?,
        "keepToolBodies": input.toggle("keep_toolbodies")?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_COMBINE, args))
}
