// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Draft panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let plane = input.plane_ref("neutral_plane")?;
    let mut args = json!({
        "faceRefs": input.faces("faces")?,
        "angle": input.expression("angle")?,
        "neutralPlane": plane,
        "angleMode": input.choice("angle_mode")?.to_ascii_lowercase(),
    });
    if !input.picks("parting_plane")?.is_empty() {
        args["partingPlane"] = json!(input.plane_ref("parting_plane")?);
    }
    if input.toggle("flip")? {
        let normal = input.plane_normal("neutral_plane", &plane)?;
        args["pullDirection"] = json!(normal.map(|part| -part));
    }
    Ok(PanelRequest::feature(featureargs::KIND_DRAFT, args))
}
