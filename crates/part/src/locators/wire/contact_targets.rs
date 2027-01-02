// SPDX-License-Identifier: GPL-2.0-only
//! The surfaces that a request names (#4405).

use super::bodies::{KeyedBody, body_of_key};
use crate::{
    eval::EvaluatedPart, features::wire_helpers::wire_err, kernel::body_queries::hex_key,
    locators::LocatorAnchor,
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::DomainError;

/// The faces and the bodies of the `targets`. Each surface is in the answer one time, because a
/// second one would count its area two times.
pub(super) fn contact_anchors(
    bodies: &[KeyedBody<'_>],
    evaluated: &EvaluatedPart,
    targets: &[SurfacingEntityRef],
) -> Result<Vec<LocatorAnchor>, DomainError> {
    if targets.is_empty() {
        return Err(wire_err("targets []", "one or more surfaces"));
    }
    let (mut full, mut single): (Vec<&KeyedBody<'_>>, Vec<(String, String)>) = Default::default();
    for target in targets {
        refuse_sketches(target)?;
        match target.reference_key.trim() {
            "" => full.extend(bodies_of(bodies, target)?),
            key => single.push(face_of(bodies, evaluated, (target, key))?),
        }
    }
    Ok(anchors_once(&full, single))
}

/// A face whose full body is a target too, and a second copy of a target, are not in the answer.
fn anchors_once(full: &[&KeyedBody<'_>], single: Vec<(String, String)>) -> Vec<LocatorAnchor> {
    let is_free = |body: &str| full.iter().all(|own| own.key != body);
    let single = single.into_iter().filter(|(body, _)| is_free(body));
    let single = single.map(|(_, key)| LocatorAnchor::Face(key));
    let full = full
        .iter()
        .map(|body| LocatorAnchor::Body(body.key.clone()));
    let mut once = Vec::new();
    for anchor in full.chain(single) {
        if !once.contains(&anchor) {
            once.push(anchor);
        }
    }
    once
}

fn refuse_sketches(target: &SurfacingEntityRef) -> Result<(), DomainError> {
    let index = target.sketch_index.as_deref();
    let index = index.map(|index| format!("targets.sketchIndex {index}"));
    let entity = (target.entity_id != 0).then(|| format!("targets.entityId {}", target.entity_id));
    match index.or(entity) {
        Some(subject) => Err(wire_err(subject, "a surface: a curve has no area")),
        None => Ok(()),
    }
}

fn bodies_of<'a, 'b>(
    bodies: &'b [KeyedBody<'a>],
    target: &SurfacingEntityRef,
) -> Result<Vec<&'b KeyedBody<'a>>, DomainError> {
    if !target.body_key.is_empty() {
        let body = body_of_key(bodies, "targets.bodyKey", &target.body_key)?;
        check_feature(body, target)?;
        return Ok(vec![body]);
    }
    let made = bodies.iter().filter(|body| is_of_feature(body, target));
    let made: Vec<_> = made.collect();
    if target.feature_id == 0 || made.is_empty() {
        let subject = format!("targets.featureId {}", target.feature_id);
        return Err(wire_err(subject, "a feature with a body, or a key"));
    }
    Ok(made)
}

fn is_of_feature(body: &KeyedBody<'_>, target: &SurfacingEntityRef) -> bool {
    body.feature.0 == target.feature_id
}

/// Two names of one target that do not agree are a mistake of the caller.
fn check_feature(body: &KeyedBody<'_>, target: &SurfacingEntityRef) -> Result<(), DomainError> {
    if target.feature_id == 0 || is_of_feature(body, target) {
        return Ok(());
    }
    let subject = format!("targets.featureId {}", target.feature_id);
    let expected = format!("{}, the feature of the body", body.feature.0);
    Err(wire_err(subject, expected))
}

fn has_face(evaluated: &EvaluatedPart, body: &KeyedBody<'_>, key: &str) -> bool {
    let (scope, document) = (evaluated.scope(), evaluated.document_guid());
    let keys = body.solid.face_reference_keys(scope, document);
    keys.is_ok_and(|keys| keys.iter().any(|own| hex_key(own) == key))
}

/// The key of the body and the key of the face.
fn face_of(
    bodies: &[KeyedBody<'_>],
    evaluated: &EvaluatedPart,
    (target, key): (&SurfacingEntityRef, &str),
) -> Result<(String, String), DomainError> {
    let key = key.to_ascii_lowercase();
    let mut owners = bodies.iter().filter(|body| has_face(evaluated, body, &key));
    let owner = owners.next().ok_or_else(|| {
        let subject = format!("targets.referenceKey {key:?}");
        wire_err(subject, "the key of a face of the part")
    })?;
    check_feature(owner, target)?;
    let is_other = !target.body_key.is_empty() && !owner.key.eq_ignore_ascii_case(&target.body_key);
    if is_other {
        let subject = format!("targets.bodyKey {:?}", target.body_key);
        let expected = format!("{:?}, the body of the face", owner.key);
        return Err(wire_err(subject, expected));
    }
    Ok((owner.key.clone(), key))
}
