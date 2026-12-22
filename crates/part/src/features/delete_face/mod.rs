// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.DeleteFace` (alias `"DF"`) (#3918).

mod panel;

use crate::{
    feature::delete_face::{DeleteFaceDefinition, DeleteFaceRecipe},
    features::spec::prelude::*,
};
pub(crate) use panel::panel_request;

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "faces",
        label: "Faces",
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Toggle {
        id: "heal",
        label: "Heal",
        default_checked: false,
    },
    FieldBlueprint::Toggle {
        id: "select_lump_or_void",
        label: "Select Lump or Void",
        default_checked: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "delete_face",
    title: "Delete Face",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.DeleteFace",
    label: "Delete Face",
    alias: "DF",
    primary_word: "DELETEFACE",
    aliases: &["DELFACE"],
    syntax: "DELETEFACE (faces) [Heal]",
    prompt: "Select faces to delete from body",
    options: &["Heal", "Void"],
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
    let args: featureargs::DeleteFace = deserialize_dto(v, featureargs::KIND_DELETE_FACE)?;
    let recipe = build_delete_face_recipe(doc, eval, &args)?;
    let def = DeleteFaceDefinition::from_recipe(recipe).map_err(|e| wire_err("deleteFace", e))?;
    Ok((
        json_name(v, "DeleteFace"),
        PartFeatureDefinition::DeleteFace(Box::new(def)),
    ))
}

fn build_delete_face_recipe(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &featureargs::DeleteFace,
) -> Result<DeleteFaceRecipe, DomainError> {
    let faces = decode_wire_refs(args.face_refs.as_deref(), "faceRefs")?;
    let first_face = faces
        .first()
        .ok_or_else(|| wire_err("faceRefs", "at least one face reference key"))?;
    let body = owner_body_for_face(&eval.evaluate(doc)?, first_face, "faceRefs")?;
    Ok(DeleteFaceRecipe {
        version: 1,
        body,
        faces,
        heal_remaining_faces: args.heal,
        select_lump_or_void: false,
    })
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::DeleteFace(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    panel_map([
        ("faces", sel_val(vec![format!("{} face(s)", r.faces.len())])),
        ("heal", PanelValue::Toggle(r.heal_remaining_faces)),
        (
            "select_lump_or_void",
            PanelValue::Toggle(r.select_lump_or_void),
        ),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::DeleteFace(d) = def else {
        return Vec::new();
    };
    vec![scalar_int(
        0,
        "Select Lump or Void",
        f64::from(u8::from(d.recipe().select_lump_or_void)),
    )]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::DeleteFace(d) = def else {
        return Err(wire_err("edit deleteFace", "DeleteFace definition"));
    };
    let mut recipe = d.recipe().clone();
    patch_delete_face_recipe(&mut recipe, req)?;
    let updated =
        DeleteFaceDefinition::from_recipe(recipe).map_err(|e| wire_err("edit deleteFace", e))?;
    Ok(PartFeatureDefinition::DeleteFace(Box::new(updated)))
}

fn patch_delete_face_recipe(
    recipe: &mut DeleteFaceRecipe,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    if let Some(raw) = req.args.0.as_ref() {
        let patch: featureargs::DeleteFace = deserialize_dto(raw, featureargs::KIND_DELETE_FACE)?;
        if raw.get("heal").is_some() {
            recipe.heal_remaining_faces = patch.heal;
        }
    }
    if let Some(flag) = scalar_f64_at(req, 0) {
        recipe.select_lump_or_void = flag != 0.0;
    }
    Ok(())
}
