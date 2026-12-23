// SPDX-License-Identifier: GPL-2.0-only//! Read the `features.add` arguments of an Emboss.
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_emboss::{EmbossType, SketchEmbossDefinition, SketchEmbossRecipe},
    },
    features::{
        add_registry::AddedFeature,
        feature_args::{
            contract_args, flag_arg, named_arg, positive_length, profile_args, refuse_unavailable,
            sole_solid_key, tilt_angle,
        },
        wire_helpers::{json_name, wire_err},
    },
};
use oblikovati_api::wire::featureargs::{self, Emboss};
use oblikovati_foundation::DomainError;
use serde_json::Value;

const SUBJECT: &str = "emboss";
const NOT_AVAILABLE: &[(&str, &str)] = &[
    (
        "profileIndices",
        "an emboss has one profile; use profileIndex",
    ),
    (
        "textEntity",
        "the outline of a sketch text is not a profile yet",
    ),
    ("wrapToFace", "the kernel cannot bend a profile onto a face"),
    (
        "thickness",
        "an emboss has a closed profile without a thin wall",
    ),
];

/// Make an Emboss on the only solid body of the part.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let args: Emboss = contract_args(v, featureargs::KIND_EMBOSS)?;
    refuse_unavailable(v, NOT_AVAILABLE, SUBJECT)?;
    let profile = profile_args(doc, v, None)?;
    let recipe = SketchEmbossRecipe {
        version: 1,
        sketch: profile.sketch,
        selection: profile.selection,
        depth: positive_length(doc, v, "depth", SUBJECT)?,
        emboss_type: emboss_type(v, args.engrave)?,
        direction_reversed: flag_arg(v, "flipDirection", SUBJECT)?,
        taper: tilt_angle(doc, v, "taper", SUBJECT)?,
        wrap_to_face: false,
        wrap_face: None,
        target_body: sole_solid_key(doc, eval, SUBJECT)?,
    };
    let emboss = SketchEmbossDefinition::from_recipe(&recipe);
    let emboss = emboss.map_err(|cause| wire_err(SUBJECT, cause))?;
    let emboss = PartFeatureDefinition::SketchEmboss(Box::new(emboss));
    Ok((json_name(v, "Emboss"), emboss))
}

/// The flag `engrave` is an older form of the type; the two must agree.
fn emboss_type(args: &Value, engrave: bool) -> Result<EmbossType, DomainError> {
    let names = [
        ("fromFace", EmbossType::EmbossFromFace),
        ("engraveFromFace", EmbossType::EngraveFromFace),
        ("fromPlane", EmbossType::EmbossEngraveFromPlane),
    ];
    let named = named_arg(args, "type", &names, SUBJECT)?;
    let has_type = args
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|text| !text.is_empty());
    match (engrave, has_type) {
        (false, _) => Ok(named),
        (true, false) => Ok(EmbossType::EngraveFromFace),
        (true, true) if named == EmbossType::EngraveFromFace => Ok(named),
        (true, true) => Err(wire_err(
            format!("emboss type {} with engrave", args["type"]),
            "engraveFromFace, or no engrave",
        )),
    }
}
