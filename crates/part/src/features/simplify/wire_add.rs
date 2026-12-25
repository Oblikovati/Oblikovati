// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Simplify.
use crate::{
    feature::simplify::{
        SimplifyBodyMode, SimplifyDefinition, SimplifyEnvelopeMode, SimplifyEnvelopeType,
        SimplifyPreset, SimplifyRecipe,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::{flag_arg, named_arg, positive_length, refuse_unavailable, require_unused},
        selection::body_key_list,
        spec::prelude::*,
    },
};

const SUBJECT: &str = "simplify";

pub(crate) const ARGS: ArgTable = ArgTable {
    text: &["maxDiagonal"],
    boolean: &["fillVoids", "removeInternal"],
    list: &["bodyKeys", "envelopeBodyKeys", "faceRefs"],
    choice: &[
        ("bodyMode", &["exclude", "include"]),
        ("envelope", &["none", "allInOne", "each", "selected"]),
        (
            "envelopeType",
            &["orthogonalBox", "orientedBox", "orientedCylinder"],
        ),
    ],
    ..NO_ARGS
};

/// The arguments of the contract that this engine has no work for.
const UNAVAILABLE: &[(&str, &str)] = &[
    ("faceRefs", "the kind deleteFace, which heals the opening"),
    ("fillVoids", "false; the engine does not fill a void"),
];

const ENVELOPE_TYPES: [(&str, SimplifyEnvelopeType); 3] = [
    ("orthogonalBox", SimplifyEnvelopeType::OrthogonalBoundingBox),
    (
        "orientedBox",
        SimplifyEnvelopeType::OrientedMinimumBoundingBox,
    ),
    (
        "orientedCylinder",
        SimplifyEnvelopeType::OrientedMinimumBoundingCylinder,
    ),
];

/// The diagonal that a recipe without a size limit keeps; it has no effect.
const NO_LIMIT_CM: f64 = 1.0;

/// Remove bodies by selection or by size, and replace the others with boxes around them.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    refuse_unavailable(v, UNAVAILABLE, SUBJECT)?;
    let modes = [
        ("exclude", SimplifyBodyMode::Exclude),
        ("include", SimplifyBodyMode::Include),
    ];
    let mut recipe = SimplifyRecipe::for_preset(SimplifyPreset::Custom);
    recipe.body_mode = named_arg(v, "bodyMode", &modes, SUBJECT)?;
    recipe.selected_bodies = body_key_list(doc, eval, v, SUBJECT, "bodyKeys")?;
    let limit = size_limit(doc, v)?;
    recipe.exclude_by_size = limit.is_some();
    recipe.max_diagonal_cm = limit.unwrap_or(NO_LIMIT_CM);
    recipe.envelope_mode = envelope_mode(v)?;
    recipe.envelope_type = named_arg(v, "envelopeType", &ENVELOPE_TYPES, SUBJECT)?;
    recipe.remove_internal_bodies = flag_arg(v, "removeInternal", SUBJECT)?;
    recipe.envelope_bodies = body_key_list(doc, eval, v, SUBJECT, "envelopeBodyKeys")?;
    require_work(&recipe)?;
    let simplify = SimplifyDefinition::from_recipe(recipe);
    let simplify = simplify.map_err(|cause| wire_err(SUBJECT, cause))?;
    let definition = PartFeatureDefinition::Simplify(Box::new(simplify));
    Ok((json_name(v, "Simplify"), definition))
}

fn envelope_mode(v: &Value) -> Result<SimplifyEnvelopeMode, DomainError> {
    let envelopes = [
        ("none", SimplifyEnvelopeMode::None),
        ("allInOne", SimplifyEnvelopeMode::AllInOne),
        ("each", SimplifyEnvelopeMode::EachTopLevel),
        ("selected", SimplifyEnvelopeMode::SelectedBodies),
    ];
    let mode = named_arg(v, "envelope", &envelopes, SUBJECT)?;
    if mode != SimplifyEnvelopeMode::SelectedBodies {
        require_unused(v, &["envelopeBodyKeys"], SUBJECT)?;
    }
    Ok(mode)
}

fn size_limit(doc: &PartDocument, v: &Value) -> Result<Option<f64>, DomainError> {
    if v.get("maxDiagonal").is_none_or(Value::is_null) {
        return Ok(None);
    }
    let limit = positive_length(doc, v, "maxDiagonal", SUBJECT)?;
    let limit = limit.resolve(doc.parameters());
    limit
        .map(Some)
        .map_err(|cause| wire_err(format!("{SUBJECT} maxDiagonal"), cause))
}

/// A feature that changes nothing would hide a wrong request.
fn require_work(recipe: &SimplifyRecipe) -> Result<(), DomainError> {
    let selects = !recipe.selected_bodies.is_empty()
        || recipe.exclude_by_size
        || recipe.remove_internal_bodies;
    let covers = match recipe.envelope_mode {
        SimplifyEnvelopeMode::None => false,
        SimplifyEnvelopeMode::SelectedBodies => !recipe.envelope_bodies.is_empty(),
        _ => true,
    };
    match selects || covers {
        true => Ok(()),
        false => Err(wire_err(
            SUBJECT,
            "bodies to select, a maximum diagonal, or an envelope",
        )),
    }
}
