// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Extrude panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, profiles) = input.profiles("profiles")?;
    let extent = extent(input)?;
    let distance = match extent {
        "distance" | "mid-plane" => Some(input.expression("distance")?),
        _ => {
            input.not_applicable(&["distance"]);
            None
        }
    };
    let args = json!({
        "sketchIndex": sketch,
        "profileIndices": profiles,
        "extent": extent,
        "distance": distance,
        "toFace": target_face(input, extent)?,
        "taper": input.nonzero_expression("taper")?,
        "operation": input.body_operation("boolean")?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_EXTRUDE, args))
}

fn extent(input: &mut PanelInput<'_>) -> Result<&'static str, DomainError> {
    let names = [
        ("Distance", "distance"),
        ("ThroughAll", "through-all"),
        ("ToNext", "to-next"),
        ("ToFace", "to-face"),
        ("Symmetric", "mid-plane"),
    ];
    input.choice_as("extent", &names)
}

fn target_face(input: &mut PanelInput<'_>, extent: &str) -> Result<Value, DomainError> {
    if extent != "to-face" {
        input.not_applicable(&["to_face"]);
        return Ok(Value::Null);
    }
    let item = input.single_pick("to_face")?;
    input.face_key("to_face", &item).map(Value::String)
}
