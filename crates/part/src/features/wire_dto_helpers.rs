// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `oblikovati_api::wire::featureargs` DTO deserialization and body/face resolution helpers.

use super::{decode_hex_bytes, parse_angle_str_rad, parse_length_str_cm, wire_err};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        FeatureId, work_axis::WorkAxisReference, work_geometry::WorkPointReference,
        work_plane::WorkPlaneReference,
    },
};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::types::{
    WORK_REF_CENTER, WORK_REF_X_AXIS, WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_Y_AXIS,
    WORK_REF_YZ_PLANE, WORK_REF_Z_AXIS,
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::WorkPlaneOrigin;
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

/// Resolve the ADR-0021 solid body reference key at 0-based `index` in `evaluated`, rejecting surface bodies.
pub(crate) fn solid_body_key_in_evaluated(
    evaluated: &EvaluatedPart,
    index: i64,
    field: &str,
) -> Result<Vec<u8>, DomainError> {
    let idx = usize::try_from(index)
        .map_err(|_| wire_err(format!("{field} {index}"), "non-negative solid body index"))?;
    let (_, body) = evaluated
        .evaluation()
        .ordered_body_slots()
        .nth(idx)
        .ok_or_else(|| wire_err(format!("{field} {index}"), "existing solid body index"))?;
    if body.is_surface() {
        let msg = format!("solid body index, got surface body at {index}");
        return Err(wire_err(field, msg));
    }
    body.body_reference_key(evaluated.scope(), evaluated.document_guid())
        .map(<[u8]>::to_vec)
        .map_err(|e| wire_err(field, e))
}

/// Evaluate the document prefix strictly before `before`, rejecting unknown feature IDs.
pub(crate) fn evaluate_before_feature(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    before: FeatureId,
    subject: &str,
) -> Result<EvaluatedPart, DomainError> {
    let pos = doc
        .features()
        .features()
        .iter()
        .position(|f| f.id() == before)
        .ok_or_else(|| wire_err(subject, format!("existing feature id, got {}", before.0)))?;
    let mut prefix = doc.clone();
    prefix.set_end_of_part(Some(pos))?;
    eval.preview_edit(&mut prefix)
}

/// Format a panel selector token for a surface body, using hex when a producer has multiple outputs.
pub(crate) fn body_selector_token(sources: &[FeatureId], idx: usize, raw: &[u8]) -> String {
    match sources.get(idx) {
        Some(&src) if sources.iter().filter(|&&f| f == src).count() == 1 => {
            format!("body:{}", src.0)
        }
        _ => crate::kernel::body_queries::hex_key(raw),
    }
}

/// Find the unique index in `sources` matching a `"body:<id>"` selector token.
pub(crate) fn unique_body_source_index(sources: &[FeatureId], raw: &str) -> Option<usize> {
    let id = raw.trim().strip_prefix("body:")?.parse::<u64>().ok()?;
    let mut matches = sources
        .iter()
        .enumerate()
        .filter(|(_, src)| src.0 == id)
        .map(|(idx, _)| idx);
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}

/// Resolve a panel body selector (`"body:<id>"`, `"feature:<id>"`, `"body/<idx>"`, 0-based index, or hex/base64 key).
pub(crate) fn resolve_body_selector(
    evaluated: &EvaluatedPart,
    raw: &str,
    field: &str,
) -> Result<Vec<u8>, DomainError> {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed
        .strip_prefix("body:")
        .or_else(|| trimmed.strip_prefix("feature:"))
    {
        return resolve_feature_body_key(evaluated, rest, trimmed, field);
    }
    if let Some(rest) = trimmed.strip_prefix("body/") {
        return resolve_indexed_body_key(evaluated, rest, trimmed, field);
    }
    if let Ok(idx) = trimmed.parse::<i64>() {
        return body_key_in_evaluated(evaluated, idx, field);
    }
    decode_wire_ref(trimmed, field)
}

fn resolve_indexed_body_key(
    evaluated: &EvaluatedPart,
    rest: &str,
    raw: &str,
    field: &str,
) -> Result<Vec<u8>, DomainError> {
    let idx = rest
        .parse::<i64>()
        .map_err(|_| wire_err(field, format!("body/<index>, got {raw:?}")))?;
    body_key_in_evaluated(evaluated, idx, field)
}

fn resolve_feature_body_key(
    evaluated: &EvaluatedPart,
    rest: &str,
    raw: &str,
    field: &str,
) -> Result<Vec<u8>, DomainError> {
    let id = rest
        .parse::<u64>()
        .map_err(|_| wire_err(field, format!("body:<id> or feature:<id>, got {raw:?}")))?;
    evaluated
        .body_reference_key(crate::feature::FeatureId(id))
        .map_err(|e| wire_err(field, format!("existing body for {raw:?} ({e})")))
}

/// Format a `WorkPlaneReference` as a canonical selector token accepted by `plane_ref`.
pub(crate) fn format_plane_ref(r: &WorkPlaneReference) -> String {
    use crate::kernel::body_queries::hex_key;
    match r {
        WorkPlaneReference::Origin(WorkPlaneOrigin::XY) => WORK_REF_XY_PLANE.into(),
        WorkPlaneReference::Origin(WorkPlaneOrigin::XZ) => WORK_REF_XZ_PLANE.into(),
        WorkPlaneReference::Origin(WorkPlaneOrigin::YZ) => WORK_REF_YZ_PLANE.into(),
        WorkPlaneReference::Feature(id) => format!("plane/{}", id.0),
        WorkPlaneReference::Face(f) => format!("face:{}", hex_key(f.key())),
        WorkPlaneReference::GoPrismFace(f) => format!("go-prism-face:{}", hex_key(f.key())),
    }
}

/// Reject a non-null unsupported choice control in `args`, permitting the unchanged `allowed_default`.
pub(crate) fn reject_unsupported_choice(
    args: &Value,
    subject: &str,
    key: &str,
    allowed_default: &str,
    expected: &str,
) -> Result<(), DomainError> {
    let Some(val) = args.get(key).filter(|v| !v.is_null()) else {
        return Ok(());
    };
    if val
        .as_str()
        .is_some_and(|s| s.eq_ignore_ascii_case(allowed_default))
    {
        return Ok(());
    }
    let msg = format!("{expected}; {key} {val} is not editable (only {allowed_default:?})");
    Err(wire_err(subject, msg))
}

/// Format a `WorkAxisReference` as a canonical selector token accepted by `axis_ref`.
pub(crate) fn format_axis_ref(r: WorkAxisReference) -> String {
    match r {
        WorkAxisReference::OriginX => WORK_REF_X_AXIS.into(),
        WorkAxisReference::OriginY => WORK_REF_Y_AXIS.into(),
        WorkAxisReference::OriginZ => WORK_REF_Z_AXIS.into(),
        WorkAxisReference::Feature(id) => format!("axis/{}", id.0),
    }
}

/// Format a `WorkPointReference` as a canonical selector token accepted by `point_ref`.
pub(crate) fn format_point_ref(r: WorkPointReference) -> String {
    match r {
        WorkPointReference::Origin => WORK_REF_CENTER.into(),
        WorkPointReference::Feature(id) => format!("point/{}", id.0),
    }
}

/// Extract a single selector string from a JSON string or 1-element string array.
pub(crate) fn json_selector_str<'a>(
    v: &'a Value,
    field: &str,
) -> Result<Option<&'a str>, DomainError> {
    let Some(raw) = v.get(field).filter(|x| !x.is_null()) else {
        return Ok(None);
    };
    if let Some(s) = raw.as_str() {
        return Ok(Some(s));
    }
    if let Some([item]) = raw.as_array().map(Vec::as_slice)
        && let Some(s) = item.as_str()
    {
        return Ok(Some(s));
    }
    Err(wire_err(field, format!("selector string, got {raw}")))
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

/// Resolve the last solid body key in `evaluated`, excluding surface bodies.
pub(crate) fn last_solid_body_key(
    evaluated: &EvaluatedPart,
    field: &str,
) -> Result<Vec<u8>, DomainError> {
    let body = evaluated
        .evaluation()
        .ordered_bodies()
        .filter(|b| !b.is_surface())
        .last()
        .ok_or_else(|| wire_err(field, "at least one evaluated solid body"))?;
    body.body_reference_key(evaluated.scope(), evaluated.document_guid())
        .map(<[u8]>::to_vec)
        .map_err(|e| wire_err(field, e))
}

fn body_owns_face(
    body: &crate::kernel::NamedSolid,
    evaluated: &EvaluatedPart,
    face_key: &[u8],
    field: &str,
) -> Result<bool, DomainError> {
    let keys = body
        .face_reference_keys(evaluated.scope(), evaluated.document_guid())
        .map_err(|e| wire_err(field, e))?;
    Ok(keys.iter().any(|k| k.as_slice() == face_key))
}

/// Resolve the body reference key that owns `face_key` in `evaluated`.
pub(crate) fn owner_body_for_face(
    evaluated: &EvaluatedPart,
    face_key: &[u8],
    field: &str,
) -> Result<Vec<u8>, DomainError> {
    for body in evaluated.evaluation().ordered_bodies() {
        if body_owns_face(body, evaluated, face_key, field)? {
            return body
                .body_reference_key(evaluated.scope(), evaluated.document_guid())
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
    use crate::feature::{thin_feature::ThinFeatureSpec, work_geometry::DatumLength};
    ThinFeatureSpec::parse_json(v, |key, raw| {
        parse_positive_thin_cm(doc, raw, key)
            .map(DatumLength::Constant)
            .map_err(|e| e.to_string())
    })
    .map_err(|e| wire_err("thinFeature", e))
}

fn parse_positive_thin_cm(doc: &PartDocument, raw: &str, key: &str) -> Result<f64, DomainError> {
    // A new feature keeps its size in a parameter, and the user must see the given value.
    let sizes = doc.parameters();
    let size = sizes.find(raw).and_then(|id| sizes.get(id));
    let given = size.map_or(raw, |size| size.source.as_str());
    parse_length_str_cm(doc, key, raw)?
        .filter(|cm| cm.is_finite() && *cm > 0.0)
        .ok_or_else(|| wire_err(format!("{key} {given:?}"), "finite positive length"))
}

/// Resolve a closed profile or, when `allow_open` is true, an open sketch chain (#4361). The chains
/// have the numbers after the last closed profile, thus each of them has one (#4432).
pub(crate) fn resolve_open_or_closed_profile(
    doc: &PartDocument,
    sk: oblikovati_sketch::DocumentSketchId,
    idx: usize,
    exclude: Option<crate::sketch::SketchEntityId>,
    allow_open: bool,
) -> Result<crate::feature::sketch_prism::SketchPrismSelection, DomainError> {
    let regions = doc.discover_sketch_profiles(sk, crate::eval::default_part_policy());
    if let Some(region) = regions.iter().flatten().nth(idx) {
        return Ok(region.selection());
    }
    if !allow_open {
        return Err(missing_closed_profile_err(regions, idx));
    }
    let closed = regions.as_ref().map_or(0, Vec::len);
    resolve_open_sketch_chain(doc, sk, idx - closed, exclude)
}

fn resolve_open_sketch_chain(
    doc: &PartDocument,
    sk: oblikovati_sketch::DocumentSketchId,
    idx: usize,
    exclude: Option<crate::sketch::SketchEntityId>,
) -> Result<crate::feature::sketch_prism::SketchPrismSelection, DomainError> {
    let placed = doc
        .sketches()
        .get(sk)
        .map_err(|e| wire_err("sketchIndex", e))?;
    crate::kernel::sketch_prism::discover_open_sketch_chains(placed.geometry(), exclude)
        .into_iter()
        .nth(idx)
        .ok_or_else(|| wire_err("profileIndex", "closed region or open sketch chain"))
}

fn missing_closed_profile_err<T, E: std::fmt::Display>(
    regions: Result<Vec<T>, E>,
    idx: usize,
) -> DomainError {
    match regions {
        Ok(list) => wire_err(
            format!("profileIndex {idx}"),
            format!("valid discovered sketch profile below {}", list.len()),
        ),
        Err(cause) => wire_err("sketch profiles", cause),
    }
}

pub(crate) fn vec3_from(raw: Option<&[f64]>, default: [f64; 3]) -> Result<[f64; 3], DomainError> {
    let Some(slice) = raw else {
        return Ok(default);
    };
    let arr = <[f64; 3]>::try_from(slice).map_err(|_| wire_err("vec3", "3 finite f64 values"))?;
    if arr.iter().any(|v| !v.is_finite()) {
        return Err(wire_err("vec3", "finite coordinates"));
    }
    Ok(arr)
}

#[cfg(test)]
#[path = "wire_dto_helpers_tests.rs"]
mod tests;
