// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Fillet panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({
        "edgeRefs": input.edges("edges")?,
        "radius": input.expression("radius")?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_FILLET, args))
}
