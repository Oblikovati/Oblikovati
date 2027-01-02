// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Zero Transforms.
use super::TARGETS;
use crate::{
    document::object_pivots::ObjectPivots,
    eval::EvaluatedPart,
    feature::zero_transforms::ZeroTransformsDefinition,
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        selection::find_body_by_key,
        spec::prelude::*,
        wire_ext::body_key_and_topo,
    },
    kernel::NamedSolid,
};
use oblikovati_api::wire::featureargs::{
    self, KIND_ZERO_TRANSFORMS, SurfacingEntityRef, ZeroTransforms,
};
use serde_json::Value;

/// The start of the name of a new feature.
const NAME: &str = "ZeroTransforms";

pub(crate) const ZERO_TRANSFORMS_ARGS: ArgTable =
    ArgTable::of(fields_of::<featureargs::ZeroTransforms>);

/// Forget the motions of bodies of the part. Their pivots are then at the origin.
pub(crate) fn add_zero_transforms(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_ZERO_TRANSFORMS;
    let request = serde_json::from_value(args.clone());
    let request: ZeroTransforms = request.map_err(|cause| wire_err(kind, cause))?;
    let part = eval.evaluate(doc)?;
    let targets = request.targets.unwrap_or_default();
    let keys = target_keys(&part, &targets)?;
    reset_pivots(doc, &part, &keys)?;
    let zero = ZeroTransformsDefinition::new(keys);
    let zero = zero.map_err(|cause| wire_err(format!("{kind}.{TARGETS}"), cause))?;
    let zero = PartFeatureDefinition::ZeroTransforms(Box::new(zero));
    Ok((NAME.into(), zero))
}

fn target_keys(
    part: &EvaluatedPart,
    targets: &[SurfacingEntityRef],
) -> Result<Vec<Vec<u8>>, DomainError> {
    let keys = targets.iter().enumerate().map(|(place, target)| {
        let label = format!("{KIND_ZERO_TRANSFORMS}.{TARGETS}[{place}]");
        target_key(part, target, &label)
    });
    keys.collect()
}

fn reset_pivots(
    doc: &mut PartDocument,
    part: &EvaluatedPart,
    keys: &[Vec<u8>],
) -> Result<(), DomainError> {
    for (slot, body) in part.evaluation().ordered_body_slots() {
        let (key, _) = body_key_and_topo(body, part, KIND_ZERO_TRANSFORMS)?;
        let has_pivots = part.local_pivots(doc, slot) != ObjectPivots::default();
        if has_pivots && keys.iter().any(|it| it[..] == key[..]) {
            doc.store_object_pivots(slot.0, ObjectPivots::default());
        }
    }
    Ok(())
}

/// The reference key of the body that `target` names.
fn target_key(
    part: &EvaluatedPart,
    target: &SurfacingEntityRef,
    label: &str,
) -> Result<Vec<u8>, DomainError> {
    if target.sketch_index.is_some() {
        return Err(refuse_curve(label));
    }
    let body = target_body(part, target, label)?;
    let (key, topology) = body_key_and_topo(body, part, KIND_ZERO_TRANSFORMS)?;
    match topology.faces {
        0 => Err(refuse_curve(label)),
        _ => Ok(key.to_vec()),
    }
}

fn refuse_curve(label: &str) -> DomainError {
    wire_err(label, "a solid or a surface; a curve has no stored motion")
}

fn target_body<'a>(
    part: &'a EvaluatedPart,
    target: &SurfacingEntityRef,
    label: &str,
) -> Result<&'a NamedSolid, DomainError> {
    let keys = [&target.body_key, &target.reference_key];
    let key = keys.into_iter().map(|key| key.trim());
    if let Some(key) = key.into_iter().find(|key| !key.is_empty()) {
        return find_body_by_key(part, &decode_wire_ref(key, label)?, label);
    }
    let mut slots = part.evaluation().ordered_body_slots();
    let found = slots.find(|((feature, _), _)| feature.0 == target.feature_id);
    let feature = target.feature_id;
    let expected = || format!("a bodyKey, or a featureId with a body, got {feature}");
    let found = found.map(|(_, body)| body);
    found.ok_or_else(|| wire_err(label, expected()))
}
