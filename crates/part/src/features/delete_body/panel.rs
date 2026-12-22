// SPDX-License-Identifier: GPL-2.0-only
//! Make the `body.delete` request of the Delete Body panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::METHOD_BODY_DELETE;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    if input.choice("scope")? != "SingleBody" {
        let expected = "SingleBody; a delete that keeps consumed bodies is not available";
        return Err(input.refuse("scope", expected));
    }
    Ok(PanelRequest {
        method: METHOD_BODY_DELETE,
        body: json!({ "bodyIndex": input.body_index("bodies")? }),
    })
}
