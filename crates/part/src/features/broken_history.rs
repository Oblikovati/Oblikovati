// SPDX-License-Identifier: GPL-2.0-only
//! A surface stays when the user deletes a curve or a surface that it was built from (#4405).
//!
//! The surface keeps its identity, its shape and its reference keys, but it stores its body: no
//! input can change it again. The part marks it, because the user must know that it is not linked.
use super::{own_sizes::OwnSizes, wire_helpers::wire_err, wire_surfacing_subd::baked_feature};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{FeatureId, FeatureReadKey, part::PartFeatureDefinition},
};
use oblikovati_api::wire::METHOD_FEATURES_DELETE;
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

type BodyKeys = BTreeMap<(FeatureId, u32), Vec<Vec<u8>>>;

/// Delete `id`. The surfaces and curves that read it stay as they are, with a broken history. A
/// reader of a different kind refuses the deletion, and then nothing changes.
///
/// # Example
/// `delete_feature(doc, eval, FeatureId(4))?;`
pub(super) fn delete_feature(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
) -> Result<(), DomainError> {
    let readers = linked_surfaces(doc, id);
    if readers.is_empty() {
        return doc.delete_feature(id);
    }
    let before = body_keys(&eval.evaluate(doc)?, id)?;
    let mut changed = doc.clone();
    for reader in readers {
        break_history(&mut changed, eval, reader)?;
    }
    changed.delete_feature(id)?;
    let after = body_keys(&eval.evaluate(&mut changed)?, id)?;
    require_same_keys(id, &before, &after)?;
    *doc = changed;
    Ok(())
}

/// The surfaces and curves that read the surface or the curve `id`. A suppressed one has no body
/// to keep.
fn linked_surfaces(doc: &PartDocument, id: FeatureId) -> Vec<FeatureId> {
    let is_surface = |it: &PartFeatureDefinition| matches!(it, PartFeatureDefinition::Surfacing(_));
    let deleted = doc.features().get(id);
    if !deleted.is_ok_and(|it| is_surface(it.definition())) {
        return Vec::new();
    }
    let key = FeatureReadKey::Feature(id);
    let readers = doc.features().features().iter().filter(|it| {
        is_surface(it.definition())
            && it.reads().keys().contains(&key)
            && !doc.feature_suppressed(it.id()).unwrap_or(true)
    });
    readers.map(|it| it.id()).collect()
}

/// Replace the definition of `id` with its present body, and delete the sizes that it had.
fn break_history(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
) -> Result<(), DomainError> {
    let sizes = OwnSizes::of(doc, id).identities();
    let base = baked_feature(doc, eval, id)?.with_broken_history(true);
    doc.replace_feature(id, PartFeatureDefinition::NonParametricBase(Box::new(base)))?;
    doc.remove_unread_parameters(&sizes)
}

/// The keys of each body, of its faces and of its edges, without the bodies of `deleted`.
fn body_keys(part: &EvaluatedPart, deleted: FeatureId) -> Result<BodyKeys, DomainError> {
    let (scope, guid) = (part.scope(), part.document_guid());
    let slots = part.evaluation().ordered_body_slots();
    let kept = slots.filter(|((feature, _), _)| *feature != deleted);
    let keys = kept.map(|(slot, body)| {
        let mut keys = vec![body.body_reference_key(scope, guid)?.to_vec()];
        keys.extend(body.face_reference_keys(scope, guid)?);
        keys.extend(body.edge_reference_keys(scope, guid)?);
        Ok((slot, keys))
    });
    let keys: Result<BodyKeys, String> = keys.collect();
    keys.map_err(|cause| wire_err(METHOD_FEATURES_DELETE, cause))
}

/// Layers, appearances and later features know a surface by its keys.
fn require_same_keys(
    id: FeatureId,
    before: &BodyKeys,
    after: &BodyKeys,
) -> Result<(), DomainError> {
    let lost = before
        .iter()
        .find(|(slot, keys)| after.get(slot) != Some(keys));
    let Some(((feature, _), _)) = lost else {
        return Ok(());
    };
    Err(wire_err(
        METHOD_FEATURES_DELETE,
        format!("an input whose readers keep their names, got {id:?}: {feature:?} would change"),
    ))
}

#[cfg(test)]
#[path = "broken_history_tests.rs"]
mod tests;
