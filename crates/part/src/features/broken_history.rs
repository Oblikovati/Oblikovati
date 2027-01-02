// SPDX-License-Identifier: GPL-2.0-only
//! A surface or a work point stays when the user deletes a curve or a surface that it was built
//! from (#4405).
//!
//! The surface keeps its identity, its shape and its reference keys, but it stores its body: no
//! input can change it again. A work point stores its place and the name of the deleted object. The
//! part marks both, because the user must know that they are not linked.
use super::{own_sizes::OwnSizes, wire_helpers::wire_err, wire_surfacing_subd::baked_feature};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        FeatureId, FeatureReadKey,
        part::PartFeatureDefinition,
        work_geometry::DatumLength,
        work_point::{WorkPointConstruction, WorkPointDefinition},
    },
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
    let (readers, points) = (linked_surfaces(doc, id), attached_points(doc, id));
    if readers.is_empty() && points.is_empty() {
        return doc.delete_feature(id);
    }
    let evaluated = eval.evaluate(doc)?;
    let before = body_keys(&evaluated, id)?;
    let mut changed = doc.clone();
    free_points(&mut changed, &evaluated, &points, id)?;
    break_histories(&mut changed, eval, &readers)?;
    changed.delete_feature(id)?;
    let after = body_keys(&eval.evaluate(&mut changed)?, id)?;
    require_same_keys(id, &before, &after)?;
    *doc = changed;
    Ok(())
}

fn is_surface(definition: &PartFeatureDefinition) -> bool {
    matches!(definition, PartFeatureDefinition::Surfacing(_))
}

/// The work points that the surface or the curve `id` gives their place.
fn attached_points(doc: &PartDocument, id: FeatureId) -> Vec<FeatureId> {
    if !doc
        .features()
        .get(id)
        .is_ok_and(|it| is_surface(it.definition()))
    {
        return Vec::new();
    }
    let key = FeatureReadKey::Feature(id);
    let points = doc.features().features().iter().filter(|it| {
        matches!(it.definition(), PartFeatureDefinition::WorkPoint(_))
            && it.reads().keys().contains(&key)
    });
    points.map(|it| it.id()).collect()
}

fn free_points(
    doc: &mut PartDocument,
    evaluated: &EvaluatedPart,
    points: &[FeatureId],
    lost: FeatureId,
) -> Result<(), DomainError> {
    let lost = doc.features().get(lost).map(|it| it.name().to_owned());
    let lost = lost.map_err(|cause| wire_err(METHOD_FEATURES_DELETE, cause.to_string()))?;
    let mut points = points.iter();
    points.try_for_each(|point| free_point(doc, evaluated, *point, &lost))
}

fn break_histories(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    readers: &[FeatureId],
) -> Result<(), DomainError> {
    let mut readers = readers.iter();
    readers.try_for_each(|reader| break_history(doc, eval, *reader))
}

/// Keep a point at its present place, with the name of its `lost` curve or surface. A point
/// without a place stays linked, and then it refuses the deletion.
fn free_point(
    doc: &mut PartDocument,
    evaluated: &EvaluatedPart,
    point: FeatureId,
    lost: &str,
) -> Result<(), DomainError> {
    let Ok(place) = evaluated.datum_point(point) else {
        return Ok(());
    };
    let fixed = WorkPointConstruction::Grounded(place.map(DatumLength::Constant));
    let free = WorkPointDefinition::new(fixed);
    let free = free.map_err(|cause| wire_err(METHOD_FEATURES_DELETE, cause.to_string()))?;
    let free = free.with_lost_reference(Some(lost.to_owned()));
    doc.replace_feature(point, PartFeatureDefinition::WorkPoint(Box::new(free)))
}

/// The surfaces and curves that read the surface or the curve `id`. A suppressed one has no body
/// to keep.
fn linked_surfaces(doc: &PartDocument, id: FeatureId) -> Vec<FeatureId> {
    if !doc
        .features()
        .get(id)
        .is_ok_and(|it| is_surface(it.definition()))
    {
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
