// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.ReplaceFace` (alias `"RF"`) (#3918).

mod panel;

use crate::{
    feature::replace_face::{ReplaceFaceDefinition, ReplaceFaceRecipe, ReplaceFaceTarget},
    features::spec::prelude::*,
};
pub(crate) use panel::panel_request;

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
    let args: featureargs::ReplaceFace = deserialize_dto(v, featureargs::KIND_REPLACE_FACE)?;
    let evaluated = eval.evaluate(doc)?;
    let recipe = build_replace_face_recipe(&evaluated, &args)?;
    let def = ReplaceFaceDefinition::from_recipe(recipe).map_err(|e| wire_err("replaceFace", e))?;
    Ok((
        json_name(v, "ReplaceFace"),
        PartFeatureDefinition::ReplaceFace(Box::new(def)),
    ))
}

fn build_replace_face_recipe(
    evaluated: &crate::eval::EvaluatedPart,
    args: &featureargs::ReplaceFace,
) -> Result<ReplaceFaceRecipe, DomainError> {
    let existing_faces = decode_wire_refs(args.face_refs.as_deref(), "faceRefs")?;
    let first = existing_faces
        .first()
        .ok_or_else(|| wire_err("faceRefs", "at least one existing face reference key"))?;
    let body = owner_body_for_face(evaluated, first, "faceRefs")?;
    let new_faces = resolve_replacement_faces(evaluated, args)?;
    Ok(ReplaceFaceRecipe {
        version: 1,
        body,
        existing_faces,
        new_faces,
        automatic_face_chain: true,
    })
}

fn resolve_replacement_faces(
    evaluated: &crate::eval::EvaluatedPart,
    args: &featureargs::ReplaceFace,
) -> Result<Vec<ReplaceFaceTarget>, DomainError> {
    let refs = replacement_ref_list(args)?;
    refs.into_iter()
        .map(|raw| {
            let face = decode_wire_ref(raw, "newFaceRefs")?;
            let body = owner_body_for_face(evaluated, &face, "newFaceRefs")?;
            Ok(ReplaceFaceTarget { body, face })
        })
        .collect()
}

fn replacement_ref_list(args: &featureargs::ReplaceFace) -> Result<Vec<&str>, DomainError> {
    if let Some(list) = args.new_face_refs.as_deref().filter(|l| !l.is_empty()) {
        return Ok(list.iter().map(String::as_str).collect());
    }
    let target = args.target_ref.trim();
    if !target.is_empty() {
        return Ok(vec![target]);
    }
    Err(wire_err(
        "newFaceRefs",
        "non-empty newFaceRefs or targetRef replacement face key",
    ))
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
    if let Some(flag) = edit_auto_chain(req) {
        recipe.automatic_face_chain = flag;
    }
    let updated =
        ReplaceFaceDefinition::from_recipe(recipe).map_err(|e| wire_err("edit replaceFace", e))?;
    Ok(PartFeatureDefinition::ReplaceFace(Box::new(updated)))
}

fn edit_auto_chain(req: &EditFeatureArgs) -> Option<bool> {
    req.args
        .0
        .as_ref()
        .and_then(|v| json_bool(v, "automaticFaceChain"))
        .or_else(|| scalar_f64_at(req, 0).map(|val| val != 0.0))
}
