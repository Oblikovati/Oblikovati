// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.ReplaceFace` (alias `"RF"`) (#3918).

use crate::{
    feature::replace_face::{ReplaceFaceDefinition, ReplaceFaceRecipe, ReplaceFaceTarget},
    features::spec::prelude::*,
};

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "existing_faces",
        label: "Existing Faces",
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Selector {
        id: "new_faces",
        label: "New Faces",
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Toggle {
        id: "auto_chain",
        label: "Automatic Face Chain",
        default_checked: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "replace_face",
    title: "Replace Face",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.ReplaceFace",
    label: "Replace Face",
    alias: "RF",
    primary_word: "REPLACEFACE",
    aliases: &["REPFACE"],
    syntax: "REPLACEFACE (existing) (new) [AutoChain]",
    prompt: "Select existing faces and replacement surface faces",
    options: &["AutoChain"],
    button_style: SMALL_ICON_BUTTON,
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
});

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let body = resolve_body_key(doc, eval, v)?;
    let existing_faces = decode_existing_faces(v)?;
    let new_faces = decode_new_faces(v)?;
    let recipe = ReplaceFaceRecipe {
        version: 1,
        body,
        existing_faces,
        new_faces,
        automatic_face_chain: json_bool(v, "automaticFaceChain").unwrap_or(true),
    };
    let def = ReplaceFaceDefinition::from_recipe(recipe).map_err(|e| wire_err("replaceFace", e))?;
    Ok((
        json_name(v, "ReplaceFace"),
        PartFeatureDefinition::ReplaceFace(Box::new(def)),
    ))
}

fn decode_existing_faces(v: &Value) -> Result<Vec<Vec<u8>>, DomainError> {
    let primary = decode_ref_keys(v, "existingFaceKeys", "existingFaceRefs")?;
    if !primary.is_empty() {
        return Ok(primary);
    }
    decode_ref_keys(v, "faceKeys", "faceRefs")
}

fn decode_new_faces(v: &Value) -> Result<Vec<ReplaceFaceTarget>, DomainError> {
    if let Some(arr) = v.get("newFaces").and_then(Value::as_array) {
        return arr.iter().map(decode_replace_face_entry).collect();
    }
    let new_body = decode_opt_key(v, "newBodyKey", "newBodyRef")?
        .ok_or_else(|| wire_err("newBodyKey", "replacement surface body reference key"))?;
    let faces = decode_ref_keys(v, "newFaceKeys", "newFaceRefs")?;
    Ok(faces
        .into_iter()
        .map(|face| ReplaceFaceTarget {
            body: new_body.clone(),
            face,
        })
        .collect())
}

fn decode_replace_face_entry(entry: &Value) -> Result<ReplaceFaceTarget, DomainError> {
    let body = decode_opt_key(entry, "bodyKey", "bodyRef")?
        .ok_or_else(|| wire_err("newFaces.bodyKey", "replacement body reference key"))?;
    let face = decode_opt_key(entry, "faceKey", "faceRef")?
        .ok_or_else(|| wire_err("newFaces.faceKey", "replacement face reference key"))?;
    Ok(ReplaceFaceTarget { body, face })
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::ReplaceFace(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    panel_map([
        (
            "existing_faces",
            sel_val(vec![format!("{} face(s)", r.existing_faces.len())]),
        ),
        (
            "new_faces",
            sel_val(vec![format!("{} face(s)", r.new_faces.len())]),
        ),
        ("auto_chain", PanelValue::Toggle(r.automatic_face_chain)),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::ReplaceFace(d) = def else {
        return Vec::new();
    };
    vec![scalar_int(
        0,
        "Automatic Face Chain",
        f64::from(u8::from(d.recipe().automatic_face_chain)),
    )]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::ReplaceFace(d) = def else {
        return Err(wire_err("edit replaceFace", "ReplaceFace definition"));
    };
    let mut recipe = d.recipe().clone();
    if let Some(flag) = req
        .args
        .0
        .as_ref()
        .and_then(|v| json_bool(v, "automaticFaceChain"))
    {
        recipe.automatic_face_chain = flag;
    } else if let Some(val) = scalar_f64_at(req, 0) {
        recipe.automatic_face_chain = val != 0.0;
    }
    let updated =
        ReplaceFaceDefinition::from_recipe(recipe).map_err(|e| wire_err("edit replaceFace", e))?;
    Ok(PartFeatureDefinition::ReplaceFace(Box::new(updated)))
}
