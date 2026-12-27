// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of an Emboss.
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        fillet::reference_identity,
        part::PartFeatureDefinition,
        sketch_emboss::{EmbossType, SketchEmbossDefinition, SketchEmbossRecipe},
        sketch_prism::SketchPrismSelection,
    },
    features::{
        add_registry::AddedFeature,
        feature_args::{
            contract_args, flag_arg, index_arg, named_arg, positive_length, profile_args,
            refuse_unavailable, sole_solid_key, tilt_angle,
        },
        wire_helpers::{dto::decode_wire_ref, json_name, sketch_at_index, wire_err},
    },
    sketch::SketchEntityId,
};
use oblikovati_api::wire::featureargs::{self, Emboss};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use serde_json::Value;

const SUBJECT: &str = "emboss";
const NOT_AVAILABLE: &[(&str, &str)] = &[(
    "profileIndices",
    "an emboss has one profile; use profileIndex",
)];

/// Make an Emboss on the only solid body of the part.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let args: Emboss = contract_args(v, featureargs::KIND_EMBOSS)?;
    refuse_unavailable(v, NOT_AVAILABLE, SUBJECT)?;
    let recipe = build_emboss_recipe(doc, eval, v, &args)?;
    let emboss =
        SketchEmbossDefinition::from_recipe(&recipe).map_err(|cause| wire_err(SUBJECT, cause))?;
    Ok((
        json_name(v, "Emboss"),
        PartFeatureDefinition::SketchEmboss(Box::new(emboss)),
    ))
}

type EmbossProfileSource = (
    DocumentSketchId,
    SketchPrismSelection,
    Option<SketchEntityId>,
);

fn build_emboss_recipe(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    args: &Emboss,
) -> Result<SketchEmbossRecipe, DomainError> {
    let source = profile_source(doc, v, args.text_entity)?;
    let wrap_face = wrap_face(args)?;
    let target_body = sole_solid_key(doc, eval, SUBJECT)?;
    let params = emboss_params(doc, v, args)?;
    let mut recipe = assemble_emboss_recipe(source, params, target_body);
    recipe.wrap_to_face = wrap_face.is_some();
    recipe.wrap_face = wrap_face;
    Ok(recipe)
}

fn assemble_emboss_recipe(
    (sketch, selection, text): EmbossProfileSource,
    (depth, emboss_type, direction_reversed, taper): EmbossParams,
    target_body: Vec<u8>,
) -> SketchEmbossRecipe {
    SketchEmbossRecipe {
        version: 1,
        sketch,
        selection,
        text,
        depth,
        emboss_type,
        direction_reversed,
        taper,
        wrap_to_face: false,
        wrap_face: None,
        target_body,
    }
}

type EmbossParams = (
    crate::feature::work_geometry::DatumLength,
    EmbossType,
    bool,
    crate::feature::work_geometry::DatumAngle,
);

fn emboss_params(
    doc: &PartDocument,
    v: &Value,
    args: &Emboss,
) -> Result<EmbossParams, DomainError> {
    Ok((
        positive_length(doc, v, "depth", SUBJECT)?,
        emboss_type(v, args.engrave)?,
        flag_arg(v, "flipDirection", SUBJECT)?,
        tilt_angle(doc, v, "taper", SUBJECT)?,
    ))
}

/// The kernel finds out if the profile can follow the face; a curved face has no way to do it yet.
fn wrap_face(args: &Emboss) -> Result<Option<Vec<u8>>, DomainError> {
    let face = (!args.wrap_to_face.is_empty()).then_some(&args.wrap_to_face);
    let subject = "emboss wrapToFace";
    let face = face
        .map(|face| decode_wire_ref(face, subject))
        .transpose()?;
    let named = face
        .as_deref()
        .map(|key| reference_identity(key, 1, subject));
    named
        .transpose()
        .map_err(|cause| wire_err(subject, cause))?;
    Ok(face)
}

type ProfileSource = (
    DocumentSketchId,
    SketchPrismSelection,
    Option<SketchEntityId>,
);

/// The letters of a text, or one closed profile of the sketch.
fn profile_source(
    doc: &PartDocument,
    args: &Value,
    text: u64,
) -> Result<ProfileSource, DomainError> {
    if text == 0 {
        let profile = profile_args(doc, args, None)?;
        return Ok((profile.sketch, profile.selection, None));
    }
    let sketch = sketch_at_index(doc, index_arg(args, "sketchIndex")?)?;
    let text_id = SketchEntityId(text);
    validate_text_profile(doc, sketch, text_id)?;
    let letters = SketchPrismSelection {
        outer: vec![],
        holes: vec![],
    };
    Ok((sketch, letters, Some(text_id)))
}

fn validate_text_profile(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    text: SketchEntityId,
) -> Result<(), DomainError> {
    let refused = |cause: String| wire_err(format!("textEntity {}", text.0), cause);
    let placed = doc
        .sketches()
        .get(sketch)
        .map_err(|c| refused(c.to_string()))?;
    placed.text_profile(text).map(|_| ()).map_err(refused)
}

/// The flag `engrave` is an older form of the type; the two must agree.
fn emboss_type(args: &Value, engrave: bool) -> Result<EmbossType, DomainError> {
    const NAMES: &[(&str, EmbossType)] = &[
        ("fromFace", EmbossType::EmbossFromFace),
        ("engraveFromFace", EmbossType::EngraveFromFace),
        ("fromPlane", EmbossType::EmbossEngraveFromPlane),
    ];
    let named = named_arg(args, "type", NAMES, SUBJECT)?;
    let has_type = args["type"].as_str().is_some_and(|t| !t.is_empty());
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
