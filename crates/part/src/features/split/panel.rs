// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Split panel.
use crate::features::panel_input::{PanelInput, PanelRequest, TargetPick};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

fn build_split_request(
    input: &mut PanelInput<'_>,
    mut args: Value,
    mode: &str,
    keep: &str,
) -> Result<PanelRequest, DomainError> {
    match input.body_or_faces("target")? {
        TargetPick::Faces(_) if mode != "splitFace" => {
            Err(input.refuse("target", "a body for SplitSolid"))
        }
        TargetPick::Faces(faces) => {
            args["faceRefs"] = json!(faces);
            Ok(PanelRequest::feature(featureargs::KIND_SPLIT, args))
        }
        TargetPick::Body(body) => {
            args["bodyKey"] = json!(body);
            args["type"] = json!(mode);
            args["keep"] = json!(keep);
            Ok(PanelRequest::feature(featureargs::KIND_SPLIT_SOLID, args))
        }
    }
}

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = cutting_tool(input)?;
    let mode = input.choice_as(
        "mode",
        &[("SplitSolid", "splitSolid"), ("SplitFace", "splitFace")],
    )?;
    let keep = input.choice_as(
        "keep_side",
        &[
            ("Both", "both"),
            ("SideA", "positive"),
            ("SideB", "negative"),
        ],
    )?;
    if mode == "splitFace" && keep != "both" {
        return Err(input.refuse("keep_side", "Both for SplitFace, which removes no material"));
    }
    build_split_request(input, args, mode, keep)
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
            "tool": "path", "sketchIndex": pick.sketch.index, "profileIndex": entity,
        })),
        _ => Err(input.refuse("tool", "a plane, or one curve: sketch:<id>/entity/<n>")),
    }
}
