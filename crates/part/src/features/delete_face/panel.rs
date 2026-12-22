// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Delete Face panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    if input.toggle("select_lump_or_void")? {
        let expected = "off; select the faces of the lump or the void";
        return Err(input.refuse("select_lump_or_void", expected));
    }
    let args = json!({
        "faceRefs": input.faces("faces")?,
        "heal": input.toggle("heal")?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_DELETE_FACE, args))
}
