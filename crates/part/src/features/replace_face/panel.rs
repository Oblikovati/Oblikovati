// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Replace Face panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    if !input.toggle("auto_chain")? {
        let expected = "on; a replacement without the face chain is not available";
        return Err(input.refuse("auto_chain", expected));
    }
    let args = json!({
        "faceRefs": input.faces("existing_faces")?,
        "newFaceRefs": input.faces("new_faces")?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_REPLACE_FACE, args))
}
