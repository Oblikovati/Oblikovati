// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Thicken panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let directions = [
        ("Positive", "positive"),
        ("Negative", "negative"),
        ("Symmetric", "symmetric"),
    ];
    let args = json!({
        "faceRefs": input.faces("faces")?,
        "thickness": input.expression("distance")?,
        "direction": input.choice_as("direction", &directions)?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_THICKEN, args))
}
