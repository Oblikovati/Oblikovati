// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Split panel.
use crate::{
    features::panel_input::{PanelInput, PanelRequest},
    kernel::body_queries::hex_key,
};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = cutting_tool(input)?;
    let modes = [("SplitSolid", "splitSolid"), ("SplitFace", "splitFace")];
    let mode = input.choice_as("mode", &modes)?;
    let sides = [
        ("Both", "both"),
        ("SideA", "positive"),
        ("SideB", "negative"),
    ];
    let keep = input.choice_as("keep_side", &sides)?;
    if mode == "splitFace" && keep != "both" {
        return Err(input.refuse("keep_side", "Both for SplitFace, which removes no material"));
    }
    let picks = input.picks("target")?;
    let is_face = |item: &String| item.starts_with("face:") || item.contains("/face/");
    if picks.iter().any(is_face) {
        if mode != "splitFace" {
            return Err(input.refuse("target", "a body for SplitSolid"));
        }
        args["faceRefs"] = json!(input.faces("target")?);
        return Ok(PanelRequest::feature(featureargs::KIND_SPLIT, args));
    }
    let bodies = input.bodies("target")?;
    let [body] = bodies.as_slice() else {
        return Err(input.refuse("target", "one body, or faces of one body"));
    };
    args["bodyKey"] = json!(hex_key(body));
    args["type"] = json!(mode);
    args["keep"] = json!(keep);
    Ok(PanelRequest::feature(featureargs::KIND_SPLIT_SOLID, args))
}

fn cutting_tool(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let item = input.single_pick("tool")?;
    if !item.starts_with("sketch:") {
        return Ok(json!({ "workPlaneRef": item }));
    }
    let mut picks = input.sketch_picks("tool")?;
    let pick = picks.remove(0);
    match pick.item {
        Some((kind, entity)) if kind == "entity" => Ok(json!({
            "tool": "path", "sketchIndex": pick.sketch, "profileIndex": entity,
        })),
        _ => Err(input.refuse("tool", "a plane, or one curve: sketch:<id>/entity/<n>")),
    }
}
