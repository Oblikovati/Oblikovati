// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Decal (#4424).
use super::KIND_DECAL;
use crate::{
    document_sketch::DocumentSketchId,
    feature::sketch_decal::{SketchDecalDefinition, SketchDecalRecipe},
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::index_arg,
        selection::face_selection,
        spec::prelude::*,
        wire_helpers::sketch_at_index,
    },
    sketch::SketchEntityId,
};

pub(crate) const ARGS: ArgTable = ArgTable {
    integer: &["sketchIndex", "imageId"],
    text: &["faceRef"],
    boolean: &["chainFaces", "wrapToFace"],
    ..NO_ARGS
};

/// Apply a sketch image as a Decal onto a named solid face.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let sketch = sketch_at_index(doc, index_arg(v, "sketchIndex")?)?;
    let image = resolve_image_id(doc, sketch, v)?;
    let (target_body, target_face) = resolve_target_face(doc, eval, v)?;
    let recipe = build_recipe(sketch, image, target_face, target_body, v)?;
    let decal =
        SketchDecalDefinition::from_recipe(&recipe).map_err(|cause| wire_err(KIND_DECAL, cause))?;
    Ok((
        json_name(v, "Decal"),
        PartFeatureDefinition::SketchDecal(Box::new(decal)),
    ))
}

fn build_recipe(
    sketch: DocumentSketchId,
    image: SketchEntityId,
    target_face: Vec<u8>,
    target_body: Vec<u8>,
    v: &Value,
) -> Result<SketchDecalRecipe, DomainError> {
    Ok(SketchDecalRecipe {
        version: 1,
        sketch,
        image,
        target_face,
        target_body,
        chain_faces: optional_bool(v, "chainFaces", true)?,
        wrap_to_face: optional_bool(v, "wrapToFace", false)?,
    })
}

fn explicit_image_id(v: &Value) -> Result<Option<SketchEntityId>, DomainError> {
    let Some(raw) = v.get("imageId").filter(|val| !val.is_null()) else {
        return Ok(None);
    };
    raw.as_u64()
        .filter(|&n| n > 0)
        .map(|id| Some(SketchEntityId(id)))
        .ok_or_else(|| wire_err("decal imageId", "a positive integer sketch image id"))
}

fn resolve_image_id(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    v: &Value,
) -> Result<SketchEntityId, DomainError> {
    if let Some(id) = explicit_image_id(v)? {
        return Ok(id);
    }
    let placed = doc
        .sketches()
        .get(sketch)
        .map_err(|c| wire_err("decal sketchIndex", c))?;
    match placed.images() {
        [only] => Ok(only.id),
        _ => Err(wire_err(
            "decal imageId",
            "an explicit imageId or a sketch with one image",
        )),
    }
}

fn resolve_target_face(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(Vec<u8>, Vec<u8>), DomainError> {
    let raw = v
        .get("faceRef")
        .and_then(Value::as_str)
        .ok_or_else(|| wire_err("decal faceRef", "a target face reference string"))?;
    let face = decode_wire_ref(raw, "decal faceRef")?;
    let part = eval.evaluate(doc)?;
    let mut picked = face_selection(&part, vec![face], None, KIND_DECAL)?;
    Ok((picked.body, picked.keys.remove(0)))
}

fn optional_bool(v: &Value, key: &str, default: bool) -> Result<bool, DomainError> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Bool(flag)) => Ok(*flag),
        Some(other) => Err(wire_err(format!("decal {key} {other}"), "a boolean")),
    }
}
