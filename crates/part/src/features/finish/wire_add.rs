// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Finish.
use super::{KIND_FINISH, panel::APPEARANCES};
use crate::{
    feature::finish::{FinishDefinition, FinishRecipe, FinishType},
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::named_arg,
        selection::face_selection,
        spec::prelude::*,
    },
};

pub(crate) const ARGS: ArgTable = ArgTable {
    text: &[
        "process",
        "thickness",
        "hardness",
        "depth",
        "description",
        "shortDescription",
        "comment",
    ],
    list: &["faceRefs", "excludedFaceRefs"],
    boolean: &["exportAllParameters"],
    choice: &[("type", super::panel::TYPES), ("appearance", APPEARANCES)],
    ..NO_ARGS
};

/// Give faces of one body a finish. The body does not change.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let part = eval.evaluate(doc)?;
    let included = face_keys(v, "faceRefs")?;
    let excluded = face_keys(v, "excludedFaceRefs")?;
    let all = [&included[..], &excluded[..]].concat();
    let picked = face_selection(&part, all, None, "finish faceRefs")?;
    let recipe = FinishRecipe {
        included_faces: included,
        excluded_faces: excluded,
        ..described_finish(v, picked.body)?
    };
    let finish = FinishDefinition::from_recipe(recipe);
    let finish = finish.map_err(|cause| wire_err(KIND_FINISH, cause))?;
    let definition = PartFeatureDefinition::Finish(Box::new(finish));
    Ok((json_name(v, "Finish"), definition))
}

/// The type and the texts of the finish; it has no faces yet.
fn described_finish(v: &Value, body: Vec<u8>) -> Result<FinishRecipe, DomainError> {
    let note = |key| text_arg(v, key);
    Ok(FinishRecipe {
        version: 1,
        body,
        included_faces: Vec::new(),
        excluded_faces: Vec::new(),
        finish_type: finish_type(v)?,
        process: note("process")?,
        appearance: appearance(v)?,
        thickness: note("thickness")?,
        hardness: note("hardness")?,
        depth: note("depth")?,
        description: note("description")?,
        short_description: note("shortDescription")?,
        comment: note("comment")?,
        export_all_parameters: json_bool(v, "exportAllParameters").unwrap_or(false),
    })
}

fn face_keys(v: &Value, key: &str) -> Result<Vec<Vec<u8>>, DomainError> {
    let raw = v.get(key).cloned().unwrap_or_default();
    let refs: Option<Vec<String>> = serde_json::from_value(raw)
        .map_err(|cause| wire_err(format!("{KIND_FINISH} {key}"), cause))?;
    decode_wire_refs(refs.as_deref(), key)
}

fn finish_type(v: &Value) -> Result<FinishType, DomainError> {
    let mut names = FinishType::ALL.map(|kind| (kind.label(), kind));
    // The first name is the default.
    names.sort_by_key(|(_, kind)| *kind != FinishType::default());
    named_arg(v, "type", &names, KIND_FINISH)
}

fn appearance(v: &Value) -> Result<String, DomainError> {
    let names: Vec<_> = APPEARANCES.iter().map(|name| (*name, *name)).collect();
    named_arg(v, "appearance", &names, KIND_FINISH).map(str::to_owned)
}

fn text_arg(v: &Value, key: &str) -> Result<String, DomainError> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(text)) => Ok(text.trim().to_owned()),
        Some(other) => Err(wire_err(format!("{KIND_FINISH} {key} {other}"), "a text")),
    }
}
