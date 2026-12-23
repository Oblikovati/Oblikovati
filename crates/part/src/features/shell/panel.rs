// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Shell panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let directions = [
        ("Inside", "inside"),
        ("Outside", "outside"),
        ("Both", "both"),
    ];
    let args = json!({
        "faceRefs": input.faces("remove_faces")?,
        "thickness": input.expression("thickness")?,
        "direction": input.choice_as("direction", &directions)?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_SHELL, args))
}
