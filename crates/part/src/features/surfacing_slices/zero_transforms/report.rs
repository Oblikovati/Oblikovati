// SPDX-License-Identifier: GPL-2.0-only
//! `objectTransforms.get`, and the transforms in the reply of a new Zero Transforms (#4405).
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{FeatureId, body_placement::BodyPlacement, part::PartFeatureDefinition},
    features::{
        wire_ext::{body_key_and_topo, encode_json},
        wire_helpers::{dto::decode_wire_ref, wire_err},
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::wire::{
    METHOD_OBJECT_TRANSFORMS_GET as GET, ObjectTransformInfo, ObjectTransformsGetArgs,
    ObjectTransformsResult, SurfaceReport,
};
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

/// No tool of this application changes the size or a pivot of a body.
const NO_SCALE: [f64; 3] = [1.0; 3];
const LOCAL_ORIGIN: [f64; 3] = [0.0; 3];

/// Answer `objectTransforms.get`; `None` for each other method.
pub(crate) fn try_dispatch_object_transforms(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    (method == GET).then(|| object_transforms(doc, eval, json))
}

fn object_transforms(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args = serde_json::from_str(json);
    let args: ObjectTransformsGetArgs = args.map_err(|cause| wire_err(GET, cause))?;
    let part = eval.evaluate(doc)?;
    let wanted = args.body_keys.unwrap_or_default();
    encode_json(&ObjectTransformsResult {
        transforms: Some(transforms_of(&part, &wanted)?),
    })
}

/// The transforms of the bodies in the sequence of `wanted`; an empty list gives all bodies.
fn transforms_of(
    part: &EvaluatedPart,
    wanted: &[String],
) -> Result<Vec<ObjectTransformInfo>, DomainError> {
    let mut all = Vec::new();
    for (slot, body) in part.evaluation().ordered_body_slots() {
        let key = hex_key(body_key_and_topo(body, part, GET)?.0);
        all.push(transform_info(key, &part.evaluation().body_placement(slot)));
    }
    if wanted.is_empty() {
        return Ok(all);
    }
    let by_key = all.into_iter().map(|info| (info.body_key.clone(), info));
    let by_key: BTreeMap<_, _> = by_key.collect();
    let wanted = wanted.iter().enumerate();
    let found = wanted.map(|(place, text)| listed_transform(&by_key, place, text));
    found.collect()
}

fn listed_transform(
    by_key: &BTreeMap<String, ObjectTransformInfo>,
    place: usize,
    text: &str,
) -> Result<ObjectTransformInfo, DomainError> {
    let label = format!("{GET}.bodyKeys[{place}]");
    let info = by_key.get(&hex_key(&decode_wire_ref(text, &label)?));
    let expected = || format!("a body that is in the part now, got {text}");
    info.cloned().ok_or_else(|| wire_err(&label, expected()))
}

fn transform_info(body_key: String, placement: &BodyPlacement) -> ObjectTransformInfo {
    ObjectTransformInfo {
        body_key,
        translation: placement.translation(),
        rotation_deg: placement.rotation_deg(),
        scale: NO_SCALE,
        rotate_pivot: LOCAL_ORIGIN,
        scale_pivot: LOCAL_ORIGIN,
    }
}

/// What the bodies of a Zero Transforms have now; `None` for each other feature.
pub(crate) fn transforms_report(
    doc: &PartDocument,
    part: &EvaluatedPart,
    id: FeatureId,
) -> Option<SurfaceReport> {
    let feature = doc.features().get(id).ok()?;
    let PartFeatureDefinition::ZeroTransforms(zero) = feature.definition() else {
        return None;
    };
    let keys: Vec<_> = zero.keys().map(hex_key).collect();
    // A later feature can replace a body with one that has another name.
    let transforms = transforms_of(part, &keys).ok()?;
    Some(SurfaceReport {
        object_transforms: Some(transforms),
        ..SurfaceReport::default()
    })
}
