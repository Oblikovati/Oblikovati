// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Copy Object.
//!
//! The previous host also had the output "Repaired Geometry", but its engine repaired nothing.
//! Use the kind `repairBodies` for that.
use super::KIND_COPY_OBJECT;
use crate::{
    feature::copy_object::{
        CopyObjectDefinition, CopyObjectMethod as Method, CopyObjectOutput as Output,
        CopyObjectRecipe,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::{flag_arg, named_arg, require_unused},
        selection::{body_key_list, find_body_by_key},
        spec::prelude::*,
    },
};

const TARGET: &str = "targetBodyKey";

const OUTPUTS: &[(&str, (Method, Output))] = &[
    ("surface", (Method::CreateObject, Output::Surface)),
    ("composite", (Method::CreateObject, Output::Composite)),
    ("join", (Method::JoinExisting, Output::Surface)),
];

pub(crate) const ARGS: ArgTable = ArgTable {
    text: &[TARGET],
    boolean: &["deleteOriginal"],
    list: &["bodyKeys"],
    choice: &[("output", &["surface", "composite", "join"])],
    ..NO_ARGS
};

fn resolve_existing_target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    method: Method,
) -> Result<Option<Vec<u8>>, DomainError> {
    match method {
        Method::JoinExisting => Ok(Some(target(doc, eval, v)?)),
        Method::CreateObject => {
            require_unused(v, &[TARGET], KIND_COPY_OBJECT)?;
            Ok(None)
        }
    }
}

/// Copy the faces of bodies into a new surface, or into a surface of the part.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let (method, output) = named_arg(v, "output", OUTPUTS, KIND_COPY_OBJECT)?;
    let recipe = CopyObjectRecipe {
        version: 1,
        source_bodies: body_key_list(doc, eval, v, KIND_COPY_OBJECT, "bodyKeys")?,
        method,
        output,
        existing_target: resolve_existing_target(doc, eval, v, method)?,
        delete_original: flag_arg(v, "deleteOriginal", KIND_COPY_OBJECT)?,
    };
    let copy = CopyObjectDefinition::from_recipe(recipe)
        .map_err(|cause| wire_err("copyObject bodyKeys", cause))?;
    Ok((
        json_name(v, output.feature_prefix()),
        PartFeatureDefinition::CopyObject(Box::new(copy)),
    ))
}

/// The surface that gets the copies. A solid would lose its volume, thus it is an error.
fn target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<Vec<u8>, DomainError> {
    let subject = format!("{KIND_COPY_OBJECT} {TARGET}");
    let text = v.get(TARGET).and_then(Value::as_str).unwrap_or_default();
    let key = decode_wire_ref(text, &subject)?;
    let part = eval.evaluate(doc)?;
    match find_body_by_key(&part, &key, &subject)?.is_surface() {
        true => Ok(key),
        false => Err(wire_err(subject, "a surface body, not a solid")),
    }
}
