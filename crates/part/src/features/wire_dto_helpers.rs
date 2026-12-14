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

/// Parse optional thin-feature JSON fields (`thinThickness`/`wallThickness`, `thinDirection`, `thinThickness2`) (#4361).
pub(crate) fn parse_thin_feature_value(
    doc: &PartDocument,
    v: &Value,
) -> Result<Option<crate::feature::thin_feature::ThinFeatureSpec>, DomainError> {
    use crate::feature::thin_feature::{ThinFeatureDirection, ThinFeatureSpec};
    use crate::feature::work_geometry::DatumLength;
    let (raw_t, raw_dir, raw_t2) = raw_thin_fields(v);
    if raw_t.is_empty() {
        return reject_orphan_thin_fields(raw_dir, raw_t2);
    }
    let thickness = DatumLength::Constant(parse_positive_thin_cm(doc, raw_t, "thinThickness")?);
    let direction =
        ThinFeatureDirection::parse(raw_dir).map_err(|e| wire_err("thinDirection", e))?;
    let thickness2 = parse_optional_thin_length(doc, raw_t2, "thinThickness2")?;
    let spec = ThinFeatureSpec {
        thickness,
        direction,
        thickness2,
    };
    spec.validate_sources()
        .map_err(|e| wire_err("thinFeature", e))?;
    Ok(Some(spec))
}

fn parse_optional_thin_length(
    doc: &PartDocument,
    raw: &str,
    key: &str,
) -> Result<Option<crate::feature::work_geometry::DatumLength>, DomainError> {
    if raw.is_empty() {
        return Ok(None);
    }
    parse_positive_thin_cm(doc, raw, key)
        .map(crate::feature::work_geometry::DatumLength::Constant)
        .map(Some)
}

fn raw_thin_fields(v: &Value) -> (&str, &str, &str) {
    let raw_t = v
        .get("thinThickness")
        .or_else(|| v.get("wallThickness"))
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    let raw_dir = v.get("thinDirection").and_then(Value::as_str).unwrap_or("");
    let raw_t2 = v
        .get("thinThickness2")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    (raw_t, raw_dir, raw_t2)
}

fn reject_orphan_thin_fields(
    raw_dir: &str,
    raw_t2: &str,
) -> Result<Option<crate::feature::thin_feature::ThinFeatureSpec>, DomainError> {
    if !raw_dir.trim().is_empty() || !raw_t2.is_empty() {
        return Err(wire_err(
            "thinDirection/thinThickness2",
            "thinThickness to be specified",
        ));
    }
    Ok(None)
}

fn parse_positive_thin_cm(doc: &PartDocument, raw: &str, key: &str) -> Result<f64, DomainError> {
    let cm = parse_length_str_cm(doc, key, raw)?
        .ok_or_else(|| wire_err(format!("{key} {raw:?}"), "finite positive length"))?;
    if !cm.is_finite() || cm <= 0.0 {
        return Err(wire_err(format!("{key} {raw:?}"), "finite positive length"));
    }
    Ok(cm)
}

/// Resolve a closed profile or, when `allow_open` is true, an open sketch chain (#4361).
pub(crate) fn resolve_open_or_closed_profile(
    doc: &PartDocument,
    sk: oblikovati_sketch::DocumentSketchId,
    idx: usize,
    exclude: Option<crate::sketch::SketchEntityId>,
    allow_open: bool,
) -> Result<crate::feature::sketch_prism::SketchPrismSelection, DomainError> {
    if let Ok(regions) = doc.discover_sketch_profiles(sk, crate::eval::default_part_policy())
        && let Some(region) = regions.get(idx)
    {
        return Ok(region.selection());
    }
    if !allow_open {
        return Err(wire_err("profileIndex", "valid discovered sketch profile"));
    }
    let placed = doc
        .sketches()
        .get(sk)
        .map_err(|e| wire_err("sketchIndex", e))?;
    crate::kernel::sketch_prism::discover_open_sketch_chains(placed.geometry(), exclude)
        .into_iter()
        .nth(idx)
        .ok_or_else(|| wire_err("profileIndex", "closed region or open sketch chain"))
}

#[cfg(test)]
#[path = "wire_dto_helpers_tests.rs"]
mod tests;
