// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Sculpt panel.
use crate::features::{
    field::NEW_SOLID,
    panel_input::{PanelInput, PanelRequest},
};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let operations = [
        ("Fill", "fill"),
        ("Remove", "remove"),
        (NEW_SOLID, "newSolid"),
    ];
    let operation = input.choice_as("operation", &operations)?;
    let mut surfaces = surfaces(input, "surfaces", "positive")?;
    surfaces.extend(self::surfaces(input, "flipped", "negative")?);
    if surfaces.is_empty() {
        return Err(input.refuse("surfaces", "at least one surface body"));
    }
    let mut args = json!({ "operation": operation, "surfaces": surfaces });
    if operation == "newSolid" {
        input.not_applicable(&["solid"]);
    } else if !input.picks("solid")?.is_empty() {
        args["affectedBodyIndex"] = json!(input.body_index("solid")?);
    }
    Ok(PanelRequest::feature(featureargs::KIND_SCULPT, args))
}

fn surfaces(
    input: &mut PanelInput<'_>,
    id: &'static str,
    direction: &str,
) -> Result<Vec<Value>, DomainError> {
    if input.picks(id)?.is_empty() {
        return Ok(Vec::new());
    }
    let bodies = input.body_indices(id)?.into_iter();
    let surface = |body| json!({ "bodyIndex": body, "direction": direction });
    Ok(bodies.map(surface).collect())
}
