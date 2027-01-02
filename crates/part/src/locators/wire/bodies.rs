// SPDX-License-Identifier: GPL-2.0-only
//! The bodies that a request names with their keys (#4405).

use crate::{
    eval::EvaluatedPart,
    feature::FeatureId,
    features::wire_helpers::wire_err,
    kernel::{NamedSolid, body_queries::hex_key},
};
use oblikovati_foundation::DomainError;

/// A body of the part with its key and the feature that made it.
pub(crate) struct KeyedBody<'a> {
    pub(crate) key: String,
    pub(crate) feature: FeatureId,
    pub(crate) solid: &'a NamedSolid,
}

/// Each body of the part, in the sequence of the list of bodies.
pub(crate) fn keyed_bodies(evaluated: &EvaluatedPart) -> Result<Vec<KeyedBody<'_>>, DomainError> {
    let bodies = evaluated.evaluation().ordered_body_slots();
    let keyed = bodies.map(|((feature, _), solid)| {
        let key = solid.body_reference_key(evaluated.scope(), evaluated.document_guid());
        Ok(KeyedBody {
            key: hex_key(key.map_err(|cause| wire_err("body key", cause))?),
            feature,
            solid,
        })
    });
    keyed.collect()
}

/// The body with the key `wanted`, which the `field` of the request has.
pub(crate) fn body_of_key<'a, 'b>(
    bodies: &'b [KeyedBody<'a>],
    field: &str,
    wanted: &str,
) -> Result<&'b KeyedBody<'a>, DomainError> {
    let found = bodies
        .iter()
        .find(|body| body.key.eq_ignore_ascii_case(wanted.trim()));
    found.ok_or_else(|| {
        let expected = format!("the key of one of the {} bodies of the part", bodies.len());
        wire_err(format!("{field} {wanted:?}"), expected)
    })
}

/// The bodies that the list `bodyKeys` of a request has.
pub(super) fn listed_bodies<'a, 'b>(
    bodies: &'b [KeyedBody<'a>],
    keys: Option<&[String]>,
) -> Result<Vec<&'b KeyedBody<'a>>, DomainError> {
    let keys = keys.unwrap_or_default().iter();
    keys.map(|key| body_of_key(bodies, "bodyKeys", key))
        .collect()
}
