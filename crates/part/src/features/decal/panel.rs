// SPDX-License-Identifier: GPL-2.0-only
//! Declarative fields of the Decal panel and its `features.add` request (#4424).
use super::KIND_DECAL;
use crate::features::{
    field::{picks, toggle},
    panel_input::{PanelInput, PanelRequest, SketchPick},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "input",
    "Input Geometry",
    &[
        picks("image", "Image", SelectorKind::SketchEntity, 1, Some(1)),
        picks("face", "Face", SelectorKind::Face, 1, Some(1)),
        toggle("chain_faces", "Automatic Face Chain", true),
        toggle("wrap_to_face", "Wrap to Face", false),
    ],
)];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let picks = input.sketch_picks("image")?;
    let faces = input.faces("face")?;
    let mut args = json!({
        "sketchIndex": picks[0].sketch.index,
        "faceRef": faces[0],
        "chainFaces": input.toggle("chain_faces")?,
        "wrapToFace": input.toggle("wrap_to_face")?,
    });
    if let Some(id) = image_entity_id(input, &picks[0])? {
        args["imageId"] = json!(id);
    }
    Ok(PanelRequest::feature(KIND_DECAL, args))
}

fn image_entity_id(input: &PanelInput<'_>, pick: &SketchPick) -> Result<Option<u64>, DomainError> {
    match &pick.item {
        None => Ok(None),
        Some((kind, id)) if kind == "image" || kind == "entity" => Ok(Some(*id)),
        Some(_) => Err(input.refuse("image", "a sketch image or sketch containing one image")),
    }
}
