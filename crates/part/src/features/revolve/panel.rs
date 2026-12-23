// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Revolve panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, profile) = input.profile("profile")?;
    let args = json!({
        "sketchIndex": sketch,
        "profileIndex": profile,
        "axisRef": axis_line(input, sketch)?,
        "angle": input.expression("angle")?,
        "operation": input.body_operation("boolean")?,
        "surface": input.toggle("surface")?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_REVOLVE, args))
}

/// The axis is a line of the profile sketch.
fn axis_line(input: &mut PanelInput<'_>, sketch: u64) -> Result<String, DomainError> {
    input.single_pick("axis")?;
    let expected = format!("sketch:{sketch}/entity/<n> of a line in the profile sketch");
    let pick = input.sketch_picks("axis");
    let pick = pick.map_err(|_| input.refuse("axis", &expected))?.remove(0);
    match pick.item {
        Some((kind, line)) if kind == "entity" && pick.sketch == sketch => {
            Ok(format!("entity/{line}"))
        }
        _ => Err(input.refuse("axis", expected)),
    }
}
