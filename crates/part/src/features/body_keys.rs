// SPDX-License-Identifier: GPL-2.0-only
//! `body.keys` and `body.owners`: a part of a long list of keys, and the body of a key (#4405).

use super::{
    wire_ext::{decode_json, encode_json},
    wire_helpers::wire_err,
};
use crate::{
    document::PartDocument,
    eval::{EntityPlace, EvaluatedPart, PartEvaluationService},
    kernel::body_queries::hex_keys,
    locators::{KeyedBody, body_of_key, keyed_bodies},
};
use oblikovati_api::wire::{
    BodyKeysArgs, BodyKeysResult, BodyOwner, BodyOwnersArgs, BodyOwnersResult,
    METHOD_BODY_KEYS as KEYS, METHOD_BODY_OWNERS as OWNERS,
};
use oblikovati_command_core::GeometryKind;
use oblikovati_foundation::DomainError;

const FACE: &str = "face";
const EDGE: &str = "edge";

/// Answer the two methods; `None` for each other method.
pub(super) fn try_dispatch_body_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    match method {
        KEYS => Some(body_keys(doc, eval, json)),
        OWNERS => Some(body_owners(doc, eval, json)),
        _ => None,
    }
}

fn body_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyKeysArgs = decode_json(KEYS, json)?;
    let evaluated = eval.evaluate(doc)?;
    let bodies = keyed_bodies(&evaluated)?;
    let body = body_of_key(&bodies, "bodyKey", &args.body_key)?;
    let keys = entity_keys(&evaluated, body, &args.kind)?;
    let (first, count) = (place("first", args.first)?, place("count", args.count)?);
    let count = if count == 0 { keys.len() } else { count };
    let part: Vec<_> = keys.iter().skip(first).take(count).cloned().collect();
    encode_json(&BodyKeysResult {
        keys: Some(hex_keys(&part)),
        total: keys.len() as i64,
    })
}

fn entity_keys(
    evaluated: &EvaluatedPart,
    body: &KeyedBody<'_>,
    kind: &str,
) -> Result<Vec<Vec<u8>>, DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let keys = match kind {
        FACE => body.solid.face_keys_in_body_order(scope, guid),
        EDGE => body.solid.edge_keys_in_body_order(scope, guid),
        _ => {
            let expected = format!("{FACE:?} or {EDGE:?}");
            return Err(wire_err(format!("kind {kind:?}"), expected));
        }
    };
    keys.map_err(|cause| wire_err(KEYS, cause))
}

fn place(field: &str, number: i64) -> Result<usize, DomainError> {
    usize::try_from(number).map_err(|_| wire_err(format!("{field} {number}"), "0 or more"))
}

fn body_owners(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyOwnersArgs = decode_json(OWNERS, json)?;
    let evaluated = eval.evaluate(doc)?;
    let bodies = keyed_bodies(&evaluated)?;
    let place_of = evaluated.entity_places();
    let keys = args.keys.unwrap_or_default().into_iter();
    let owners = keys.map(|key| owner_of(&bodies, &place_of, &key));
    encode_json(&BodyOwnersResult {
        owners: Some(owners.collect::<Result<_, _>>()?),
    })
}

fn owner_of(
    bodies: &[KeyedBody<'_>],
    place_of: &impl Fn(GeometryKind, &str) -> Option<EntityPlace>,
    wanted: &str,
) -> Result<BodyOwner, DomainError> {
    // A key has one text form in the lists, which is in lower case.
    let found = found_place(bodies, place_of, &wanted.trim().to_ascii_lowercase());
    let (kind, body, index) = found.ok_or_else(|| {
        let expected = "the key of a face, of an edge or of a body of the part";
        wire_err(format!("keys {wanted:?}"), expected)
    })?;
    Ok(BodyOwner {
        key: wanted.to_owned(),
        body_key: bodies[body].key.clone(),
        body_index: body as i64,
        kind: kind.into(),
        index: index as i64,
    })
}

/// The kind of the key, the number of its body, and its place in this body.
fn found_place(
    bodies: &[KeyedBody<'_>],
    place_of: &impl Fn(GeometryKind, &str) -> Option<EntityPlace>,
    key: &str,
) -> Option<(&'static str, usize, usize)> {
    if let Some(body) = bodies.iter().position(|body| body.key == key) {
        return Some(("body", body, 0));
    }
    let mut kinds = [(GeometryKind::Face, FACE), (GeometryKind::Edge, EDGE)].into_iter();
    kinds.find_map(|(kind, name)| {
        let (body, index, _) = place_of(kind, key)?;
        Some((name, body, index))
    })
}

#[cfg(test)]
#[path = "body_keys_tests.rs"]
mod tests;
