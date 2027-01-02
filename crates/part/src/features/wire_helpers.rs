// SPDX-License-Identifier: GPL-2.0-only
//! Shared wire parsing, scalar, reference, and profile/body lookup helpers used by
//! vertically colocated `crates/part/src/features/<name>/` slices.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        work_axis::WorkAxisReference,
        work_geometry::{DatumLength, WorkPointReference},
        work_plane::{WorkPlaneFaceReference, WorkPlaneReference},
    },
};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::{
    types::{
        WORK_REF_CENTER, WORK_REF_X_AXIS, WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_Y_AXIS,
        WORK_REF_YZ_PLANE, WORK_REF_Z_AXIS,
    },
    wire::{EditFeatureArgs, FeatureScalar},
};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_sketch::{DocumentSketchId, WorkPlaneOrigin};
use serde_json::Value;

#[path = "wire_dto_helpers.rs"]
pub(crate) mod dto;

pub(crate) fn wire_err(subject: impl Into<String>, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: detail.to_string(),
    }
}

pub(crate) fn require_non_empty_edit(req: &EditFeatureArgs) -> Result<(), DomainError> {
    let has_scalars = !req.scalars.as_deref().unwrap_or_default().is_empty();
    let has_repick = !req.repick.as_deref().unwrap_or_default().is_empty();
    let has_args = req.args.0.as_ref().is_some_and(|v| !v.is_null());
    if has_scalars || has_repick || has_args {
        return Ok(());
    }
    Err(wire_err(
        "edit feature",
        "at least one scalar, repick, or args patch",
    ))
}

pub(crate) fn first_scalar_f64(req: &EditFeatureArgs) -> Result<f64, DomainError> {
    scalar_f64_at(req, 0).ok_or_else(|| wire_err("edit scalars", "numeric scalar at index 0"))
}

pub(crate) fn scalar_f64_at(req: &EditFeatureArgs, idx: i64) -> Option<f64> {
    req.scalars
        .as_deref()?
        .iter()
        .find(|s| s.index == idx)
        .and_then(|s| parse_leading_f64(&s.value))
}

pub(crate) fn parse_leading_f64(raw: &str) -> Option<f64> {
    raw.split_whitespace()
        .next()?
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

/// Scalar slot metadata for normalizing `features.edit` scalar edits (#4445).
/// Numeric slots leave `allowed_tokens` empty; enum-backed slots declare their exact
/// accepted tokens (matched ASCII case-insensitively).
pub(crate) struct ScalarEditSlot<'a> {
    pub(crate) scalar: &'a FeatureScalar,
    pub(crate) allowed_tokens: &'static [&'static str],
}

/// Convert each unit-bearing scalar edit into the canonical unit of its slot (`cm`, `deg`, or
/// unitless) before any feature slice reads it (#4445). A plain number keeps its present meaning.
pub(crate) fn normalize_edit_scalars(
    doc: &PartDocument,
    slots: &[ScalarEditSlot<'_>],
    req: &mut EditFeatureArgs,
) -> Result<(), DomainError> {
    let Some(edits) = req.scalars.as_mut() else {
        return Ok(());
    };
    for edit in edits.iter_mut() {
        let Some(slot) = slots.iter().find(|s| s.scalar.index == edit.index) else {
            continue;
        };
        if is_allowed_enum_token(slot, &edit.value) {
            continue;
        }
        edit.value = format!("{}", convert_scalar_edit(doc, slot.scalar, &edit.value)?);
    }
    Ok(())
}

fn is_allowed_enum_token(slot: &ScalarEditSlot<'_>, raw: &str) -> bool {
    let trimmed = raw.trim();
    slot.allowed_tokens
        .iter()
        .any(|token| trimmed.eq_ignore_ascii_case(token))
}

fn convert_scalar_edit(
    doc: &PartDocument,
    slot: &FeatureScalar,
    raw: &str,
) -> Result<f64, DomainError> {
    let trimmed = raw.trim();
    if let Some(plain) = trimmed.parse::<f64>().ok().filter(|v| v.is_finite()) {
        return Ok(plain);
    }
    let (dim, ex) = expected_scalar_dimension(&slot.unit);
    let subj = format!("scalar {} ({})", slot.index, slot.label);
    let qty = eval_scalar_expr(doc, &subj, ex, raw, trimmed)?;
    if !qty.value.is_finite() || (qty.dimension != dim && qty.dimension != Dimension::Unitless) {
        let detail = format!("{dim:?} such as {ex}, got {raw:?} ({:?})", qty.dimension);
        return Err(wire_err(subj, detail));
    }
    Ok(scale_to_slot_unit(&slot.unit, qty.dimension, qty.value))
}

fn eval_scalar_expr(
    doc: &PartDocument,
    subj: &str,
    ex: &str,
    raw: &str,
    trimmed: &str,
) -> Result<oblikovati_foundation::Quantity, DomainError> {
    doc.parameters()
        .evaluate_expression(trimmed)
        .map_err(|e| wire_err(subj, format!("expression such as {ex}, got {raw:?}: {e}")))
}

fn expected_scalar_dimension(unit: &str) -> (Dimension, &'static str) {
    match unit {
        "cm" | "mm" => (Dimension::Length, "\"40 mm\""),
        "deg" | "rad" => (Dimension::Angle, "\"60 deg\""),
        _ => (Dimension::Unitless, "\"2\""),
    }
}

fn scale_to_slot_unit(unit: &str, dim: Dimension, value: f64) -> f64 {
    if dim == Dimension::Unitless {
        return value;
    }
    match unit {
        "mm" => value * 10.0,
        "deg" => value.to_degrees(),
        _ => value,
    }
}

pub(crate) fn scalar(index: i64, label: &str, unit: &str, value: f64) -> FeatureScalar {
    FeatureScalar {
        index,
        label: label.into(),
        unit: unit.into(),
        value,
        integer: false,
        expression: String::new(),
        parameter_id: 0,
    }
}

pub(crate) fn scalar_int(index: i64, label: &str, value: f64) -> FeatureScalar {
    FeatureScalar {
        integer: true,
        ..scalar(index, label, "", value)
    }
}

pub(crate) fn json_name(v: &Value, fallback: &str) -> String {
    v.get("name")
        .and_then(Value::as_str)
        .filter(|name| !name.trim().is_empty())
        .unwrap_or(fallback)
        .into()
}

pub(crate) fn json_opt_length_cm(
    doc: &PartDocument,
    v: &Value,
    key: &str,
) -> Result<Option<f64>, DomainError> {
    let Some(raw) = v.get(key).filter(|raw| !raw.is_null()) else {
        return Ok(None);
    };
    if let Some(n) = raw.as_f64() {
        return n
            .is_finite()
            .then_some(Some(n))
            .ok_or_else(|| wire_err(key, "finite length"));
    }
    let text = raw
        .as_str()
        .ok_or_else(|| wire_err(key, "finite number, length expression, or parameter name"))?;
    parse_length_str_cm(doc, key, text)
}

pub(super) fn parse_length_str_cm(
    doc: &PartDocument,
    key: &str,
    raw: &str,
) -> Result<Option<f64>, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let qty = doc
        .parameters()
        .evaluate_expression(trimmed)
        .map_err(|e| wire_err(key, e))?;
    length_cm_from_quantity(doc, key, trimmed, qty.dimension, qty.value).map(Some)
}

fn length_cm_from_quantity(
    doc: &PartDocument,
    key: &str,
    trimmed: &str,
    dimension: Dimension,
    value: f64,
) -> Result<f64, DomainError> {
    match dimension {
        Dimension::Length => Ok(value),
        Dimension::Unitless => Ok(doc
            .parameters()
            .units()
            .from_preferred(value, Dimension::Length)
            .value),
        other => Err(wire_err(
            key,
            format!("length quantity, got {other:?} for {trimmed:?}"),
        )),
    }
}

pub(crate) fn json_length_cm(
    doc: &PartDocument,
    v: &Value,
    key: &str,
    default: f64,
) -> Result<f64, DomainError> {
    Ok(json_opt_length_cm(doc, v, key)?.unwrap_or(default))
}

pub(crate) fn json_datum_length(
    doc: &PartDocument,
    v: &Value,
    key: &str,
    default: f64,
) -> Result<DatumLength, DomainError> {
    if let Some(text) = v.get(key).and_then(Value::as_str) {
        let trimmed = text.trim();
        if !trimmed.is_empty()
            && let Some(pid) = doc.parameters().find(trimmed)
        {
            return Ok(DatumLength::Parameter(pid));
        }
    }
    Ok(DatumLength::Constant(json_length_cm(doc, v, key, default)?))
}

pub(crate) fn json_opt_angle_rad(
    doc: &PartDocument,
    v: &Value,
    key: &str,
) -> Result<Option<f64>, DomainError> {
    let Some(raw) = v.get(key).filter(|raw| !raw.is_null()) else {
        return Ok(None);
    };
    if let Some(deg) = raw.as_f64() {
        return deg
            .is_finite()
            .then_some(Some(deg.to_radians()))
            .ok_or_else(|| wire_err(key, "finite angle"));
    }
    let text = raw
        .as_str()
        .ok_or_else(|| wire_err(key, "finite degrees, angle expression, or parameter name"))?;
    parse_angle_str_rad(doc, key, text)
}

pub(super) fn parse_angle_str_rad(
    doc: &PartDocument,
    key: &str,
    raw: &str,
) -> Result<Option<f64>, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let qty = doc
        .parameters()
        .evaluate_expression(trimmed)
        .map_err(|e| wire_err(key, e))?;
    angle_rad_from_quantity(key, trimmed, qty.dimension, qty.value).map(Some)
}

fn angle_rad_from_quantity(
    key: &str,
    trimmed: &str,
    dimension: Dimension,
    value: f64,
) -> Result<f64, DomainError> {
    match dimension {
        Dimension::Angle => Ok(value),
        Dimension::Unitless => Ok(value.to_radians()),
        other => Err(wire_err(
            key,
            format!("angle quantity, got {other:?} for {trimmed:?}"),
        )),
    }
}

pub(crate) fn json_u64(v: &Value, key: &str) -> Option<u64> {
    v.get(key).and_then(Value::as_u64)
}

pub(crate) fn json_bool(v: &Value, key: &str) -> Option<bool> {
    v.get(key).and_then(Value::as_bool)
}

pub(crate) fn json_str_list(v: &Value, key: &str) -> Result<Vec<String>, DomainError> {
    let arr = v
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| wire_err(key, "non-empty string array"))?;
    arr.iter()
        .map(|item| {
            item.as_str()
                .map(str::to_owned)
                .ok_or_else(|| wire_err(key, "string element"))
        })
        .collect()
}

/// Find the sketch of a `sketchIndex` argument, which is a position.
pub(crate) fn sketch_at_index(
    doc: &PartDocument,
    raw: u64,
) -> Result<DocumentSketchId, DomainError> {
    let index = i64::try_from(raw).map_err(|cause| wire_err("sketchIndex", cause))?;
    let sketch = doc.sketches().at_wire_index(index);
    sketch
        .map(|item| item.id())
        .map_err(|cause| wire_err("sketchIndex", cause))
}

pub(crate) fn resolve_body_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<Vec<u8>, DomainError> {
    let body_feature = parse_opt_body_feature(v)?;
    if let Some(raw) = v.get("bodyKey").filter(|val| !val.is_null()) {
        return decode_base64_body_key(raw, "bodyKey");
    }
    let evaluated = eval.evaluate(doc)?;
    let fid = body_feature.unwrap_or_else(|| {
        evaluated
            .evaluation()
            .ordered_body_slots()
            .last()
            .map(|((id, _), _)| id)
            .unwrap_or_else(|| FeatureId(last_feature_id(doc)))
    });
    evaluated.body_reference_key(fid)
}

pub(crate) fn decode_base64_body_key(raw: &Value, field: &str) -> Result<Vec<u8>, DomainError> {
    let expected = "non-empty base64 body reference key";
    let text = raw
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| wire_err(field, format!("got {raw}; expected {expected}")))?;
    let bytes = STANDARD
        .decode(text)
        .map_err(|e| wire_err(field, format!("got {raw} ({e}); expected {expected}")))?;
    if bytes.is_empty() {
        return Err(wire_err(field, format!("got {raw}; expected {expected}")));
    }
    Ok(bytes)
}

fn parse_opt_body_feature(v: &Value) -> Result<Option<FeatureId>, DomainError> {
    let Some(raw) = v.get("bodyFeature").filter(|val| !val.is_null()) else {
        return Ok(None);
    };
    let id = raw.as_u64().ok_or_else(|| {
        wire_err(
            "bodyFeature",
            format!("got {raw}; expected non-negative integer feature id"),
        )
    })?;
    Ok(Some(FeatureId(id)))
}

pub(crate) fn decode_hex_bytes(field: &str, raw: &str) -> Result<Vec<u8>, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || !trimmed.is_ascii() || !trimmed.len().is_multiple_of(2) {
        return Err(wire_err(
            field,
            format!("non-empty even-length ASCII hex string, got {raw:?}"),
        ));
    }
    trimmed
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let pair_str = std::str::from_utf8(pair).map_err(|e| wire_err(field, e))?;
            u8::from_str_radix(pair_str, 16)
                .map_err(|_| wire_err(field, format!("valid hex string, got {raw:?}")))
        })
        .collect()
}

pub(crate) fn resolve_body_and_face(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(Vec<u8>, Vec<u8>), DomainError> {
    let body = resolve_body_key(doc, eval, v)?;
    let raw = v
        .get("faceKey")
        .and_then(Value::as_str)
        .ok_or_else(|| wire_err("faceKey", "base64 face reference key"))?;
    let face = STANDARD.decode(raw).map_err(|e| wire_err("faceKey", e))?;
    Ok((body, face))
}

fn last_feature_id(doc: &PartDocument) -> u64 {
    doc.features().features().last().map_or(0, |f| f.id().0)
}

pub(crate) fn plane_ref(raw: &str) -> Result<WorkPlaneReference, DomainError> {
    if let Some(hex) = raw.strip_prefix("face:") {
        return parse_plane_face_ref(hex).map(WorkPlaneReference::Face);
    }
    if let Some(hex) = raw.strip_prefix("go-prism-face:") {
        return parse_plane_face_ref(hex).map(WorkPlaneReference::GoPrismFace);
    }
    match raw {
        WORK_REF_XY_PLANE => Ok(WorkPlaneReference::Origin(WorkPlaneOrigin::XY)),
        WORK_REF_XZ_PLANE => Ok(WorkPlaneReference::Origin(WorkPlaneOrigin::XZ)),
        WORK_REF_YZ_PLANE => Ok(WorkPlaneReference::Origin(WorkPlaneOrigin::YZ)),
        other => parse_datum_id(other, "plane/").map(WorkPlaneReference::Feature),
    }
}

fn parse_plane_face_ref(hex: &str) -> Result<WorkPlaneFaceReference, DomainError> {
    let bytes = decode_hex_bytes("face", hex)?;
    WorkPlaneFaceReference::new(bytes).map_err(|e| {
        let msg = format!("valid face reference key, got {hex:?} ({e})");
        wire_err("plane face ref", msg)
    })
}

pub(crate) fn axis_ref(raw: &str) -> Result<WorkAxisReference, DomainError> {
    match raw {
        WORK_REF_X_AXIS => Ok(WorkAxisReference::OriginX),
        WORK_REF_Y_AXIS => Ok(WorkAxisReference::OriginY),
        WORK_REF_Z_AXIS => Ok(WorkAxisReference::OriginZ),
        other => parse_datum_id(other, "axis/").map(WorkAxisReference::Feature),
    }
}

pub(crate) fn point_ref(raw: &str) -> Result<WorkPointReference, DomainError> {
    if raw == WORK_REF_CENTER {
        return Ok(WorkPointReference::Origin);
    }
    parse_datum_id(raw, "point/").map(WorkPointReference::Feature)
}

fn parse_datum_id(raw: &str, prefix: &str) -> Result<FeatureId, DomainError> {
    let digits = raw.strip_prefix(prefix).unwrap_or(raw);
    digits
        .parse::<u64>()
        .map(FeatureId)
        .map_err(|_| wire_err(prefix, format!("valid datum ref {raw:?}")))
}

pub(crate) use self::dto::vec3_from;

pub(crate) use crate::features::wire_plane_ref::{
    ResolvedPlaneRef, origin_plane_ref, plane_at_index, resolve_origin_or_work_plane,
};

#[cfg(test)]
#[path = "wire_helpers_tests.rs"]
mod tests;
