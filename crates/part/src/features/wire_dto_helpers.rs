// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `oblikovati_api::wire::featureargs` DTO deserialization and body/face resolution helpers.

use super::{decode_hex_bytes, parse_angle_str_rad, parse_length_str_cm, wire_err};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_foundation::DomainError;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Deserialize a canonical `oblikovati_api::wire::featureargs` DTO from JSON `Value`.
pub(crate) fn deserialize_dto<T: DeserializeOwned>(
    v: &Value,
    kind: &str,
) -> Result<T, DomainError> {
    serde_json::from_value(v.clone()).map_err(|e| wire_err(kind, e))
}

/// Decode one wire reference key (canonical lowercase/uppercase hex, with base64 fallback).
pub(crate) fn decode_wire_ref(raw: &str, field: &str) -> Result<Vec<u8>, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(wire_err(field, "non-empty reference key"));
    }
    if trimmed.len().is_multiple_of(2) && trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return decode_hex_bytes(field, trimmed);
    }
    STANDARD.decode(trimmed).map_err(|e| wire_err(field, e))
}

/// Decode a list of wire reference keys from a canonical `Option<&[String]>` DTO field.
pub(crate) fn decode_wire_refs(
    refs: Option<&[String]>,
    field: &str,
) -> Result<Vec<Vec<u8>>, DomainError> {
    refs.unwrap_or_default()
        .iter()
        .map(|raw| decode_wire_ref(raw, field))
        .collect()
}

/// Resolve the ADR-0021 body reference key at 0-based `index` in `evaluated`.
pub(crate) fn body_key_in_evaluated(
    evaluated: &EvaluatedPart,
    index: i64,
    field: &str,
) -> Result<Vec<u8>, DomainError> {
    let idx = usize::try_from(index)
        .map_err(|_| wire_err(format!("{field} {index}"), "non-negative body index"))?;
    let (_, solid) = evaluated
        .evaluation()
        .ordered_body_slots()
        .nth(idx)
        .ok_or_else(|| wire_err(format!("{field} {index}"), "existing body index"))?;
    solid
        .body_reference_key(evaluated.scope(), evaluated.document_guid())
        .map(<[u8]>::to_vec)
        .map_err(|e| wire_err(field, e))
}

/// Resolve the first solid body key (or first body key) in `evaluated`.
pub(crate) fn primary_solid_body_key(
    evaluated: &EvaluatedPart,
    field: &str,
) -> Result<Vec<u8>, DomainError> {
    let body = evaluated
        .evaluation()
        .ordered_bodies()
        .find(|b| !b.is_surface())
        .or_else(|| evaluated.evaluation().ordered_bodies().next())
        .ok_or_else(|| wire_err(field, "at least one evaluated solid body"))?;
    body.body_reference_key(evaluated.scope(), evaluated.document_guid())
        .map(<[u8]>::to_vec)
        .map_err(|e| wire_err(field, e))
}

/// Resolve the last solid body key (or last body key) in `evaluated`.
pub(crate) fn last_solid_body_key(
    evaluated: &EvaluatedPart,
    field: &str,
) -> Result<Vec<u8>, DomainError> {
    let body = evaluated
        .evaluation()
        .ordered_bodies()
        .filter(|b| !b.is_surface())
        .last()
        .or_else(|| evaluated.evaluation().ordered_bodies().last())
        .ok_or_else(|| wire_err(field, "at least one evaluated solid body"))?;
    body.body_reference_key(evaluated.scope(), evaluated.document_guid())
        .map(<[u8]>::to_vec)
        .map_err(|e| wire_err(field, e))
}

/// Resolve the body reference key that owns `face_key` in `evaluated`.
pub(crate) fn owner_body_for_face(
    evaluated: &EvaluatedPart,
    face_key: &[u8],
    field: &str,
) -> Result<Vec<u8>, DomainError> {
    let scope = evaluated.scope();
    let guid = evaluated.document_guid();
    for body in evaluated.evaluation().ordered_bodies() {
        let keys = body
            .face_reference_keys(scope, guid)
            .map_err(|e| wire_err(field, e))?;
        if keys.iter().any(|k| k.as_slice() == face_key) {
            return body
                .body_reference_key(scope, guid)
                .map(<[u8]>::to_vec)
                .map_err(|e| wire_err(field, e));
        }
    }
    Err(wire_err(
        field,
        "face reference key belonging to an evaluated body",
    ))
}

/// Resolve target body from explicit `bodyIndex`/`bodyKey` if present, otherwise primary solid body.
pub(crate) fn resolve_solid_target_body(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    field: &str,
) -> Result<Vec<u8>, DomainError> {
    if let Some(raw) = v.get("bodyKey").and_then(Value::as_str) {
        return decode_wire_ref(raw, "bodyKey");
    }
    let evaluated = eval.evaluate(doc)?;
    if let Some(idx) = v.get("bodyIndex").and_then(Value::as_i64) {
        return body_key_in_evaluated(&evaluated, idx, "bodyIndex");
    }
    primary_solid_body_key(&evaluated, field)
}

/// Evaluate a canonical DTO length string into centimeters, returning `default_cm` when empty.
pub(crate) fn eval_length_expr_cm(
    doc: &PartDocument,
    raw: &str,
    key: &str,
    default_cm: f64,
) -> Result<f64, DomainError> {
    Ok(parse_length_str_cm(doc, key, raw)?.unwrap_or(default_cm))
}

/// Evaluate a canonical DTO angle string into radians, returning `default_deg` when empty.
pub(crate) fn eval_angle_expr_rad(
    doc: &PartDocument,
    raw: &str,
    key: &str,
    default_deg: f64,
) -> Result<f64, DomainError> {
    Ok(parse_angle_str_rad(doc, key, raw)?.unwrap_or_else(|| default_deg.to_radians()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::wire::featureargs;
    use serde_json::json;

    #[test]
    fn decode_wire_ref_decodes_hex_base64_and_rejects_empty() {
        assert_eq!(
            decode_wire_ref("deadbeef", "faceRefs").unwrap(),
            vec![0xde, 0xad, 0xbe, 0xef]
        );
        let b64 = STANDARD.encode([1u8, 2, 3, 4]);
        assert_eq!(decode_wire_ref(&b64, "faceRefs").unwrap(), vec![1, 2, 3, 4]);
        assert!(decode_wire_ref("   ", "faceRefs").is_err());
    }

    #[test]
    fn deserialize_dto_accepts_canonical_solid_modify_payloads() {
        let comb: featureargs::Combine = deserialize_dto(
            &json!({"targetIndex": 0, "toolIndices": [1, 2], "operation": "cut", "keepToolBodies": true}),
            featureargs::KIND_COMBINE,
        )
        .unwrap();
        assert_eq!(comb.target_index, 0);
        assert_eq!(comb.tool_indices, Some(vec![1, 2]));
        assert!(comb.keep_tool_bodies);

        let draft: featureargs::Draft = deserialize_dto(
            &json!({"faceRefs": ["0a0b"], "angle": "7 deg", "neutralPlane": "origin/plane/xy"}),
            featureargs::KIND_DRAFT,
        )
        .unwrap();
        assert_eq!(draft.angle, "7 deg");
        assert_eq!(draft.neutral_plane, "origin/plane/xy");
    }
}
