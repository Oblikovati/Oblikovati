// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Fillet panel.
use super::VARIABLE;
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let edges = input.edges("edges")?;
    let radius = input.expression("radius")?;
    let args = match input.choice("type")? == VARIABLE {
        true => json!({ "edgeSets": [{
            "edgeRefs": edges,
            "startRadius": radius,
            "endRadius": input.expression("end_radius")?,
        }] }),
        false => json!({ "edgeRefs": edges, "radius": radius }),
    };
    input.not_applicable(&["end_radius"]);
    Ok(PanelRequest::feature(featureargs::KIND_FILLET, args))
}
