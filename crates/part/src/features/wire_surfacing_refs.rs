// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `(FeatureId, ReferenceKey)` and `(SketchIndex, EntityId)` input resolver
//! and shared JSON helpers for Part surfacing features (#4261).

#[path = "wire_surfacing_refs_lookup.rs"]
mod lookup;

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        non_parametric_base::BrepBodyModel,
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingInputRefs,
            SurfacingOperation, resolve_curve_ref, resolve_surface_body_ref,
        },
    },
    features::wire_helpers::wire_err,
    kernel::body_queries::hex_key,
    surfacing::{NurbsCurve3D, primary_surfaces::NurbsSurfacePatch},
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::{Dimension, DomainError};
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Resolved surface input with its optional bound `(FeatureId, ReferenceKey)` reference.
pub(super) struct ResolvedSurfaceInput {
    pub(super) patch: NurbsSurfacePatch,
    pub(super) body: Option<BrepBodyModel>,
    pub(super) geom_ref: Option<SurfacingGeometryRef>,
}

/// Resolved 3D curve input with its optional bound `(FeatureId, ReferenceKey)` or sketch reference.
pub(super) struct ResolvedCurveInput {
    pub(super) curve: NurbsCurve3D,
    pub(super) geom_ref: Option<SurfacingGeometryRef>,
}

/// Validate, bind IDs, and construct a [`PartFeatureDefinition::Surfacing`] with provenance refs.
pub(super) fn finalize_with_refs(
    doc: &PartDocument,
    kind: &str,
    requested: Option<String>,
    op: SurfacingOperation,
    input_refs: SurfacingInputRefs,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let prefix = op.default_feature_prefix();
    let snap = doc.to_eval_snapshot();
    let def = SurfacingFeatureDefinition::new_with_refs(op, input_refs)
        .map_err(|e| wire_err(kind, e))?
        .with_bound_ids(&snap);
    let name = requested
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| format!("{prefix}{}", doc.features().features().len() + 1));
    Ok((name, PartFeatureDefinition::Surfacing(Box::new(def))))
}

/// Collect optional geometry refs into a `Vec<SurfacingGeometryRef>`.
pub(super) fn collect_refs(
    refs: impl IntoIterator<Item = Option<SurfacingGeometryRef>>,
) -> Vec<SurfacingGeometryRef> {
    refs.into_iter().flatten().collect()
}

/// Parse a JSON object as a canonical [`SurfacingEntityRef`].
pub(super) fn parse_entity_ref(
    value: &Value,
    label: &str,
) -> Result<SurfacingEntityRef, DomainError> {
    let parsed: SurfacingEntityRef = serde_json::from_value(value.clone()).map_err(|_| {
        wire_err(
            label,
            "canonical SurfacingEntityRef ({featureId, referenceKey/bodyKey} or {sketchIndex, entityId})",
        )
    })?;
    if is_empty_ref(&parsed) {
        return Err(wire_err(
            label,
            "non-empty SurfacingEntityRef (featureId, referenceKey, bodyKey, or sketchIndex)",
        ));
    }
    Ok(parsed)
}

/// Resolve a surface field via canonical [`SurfacingEntityRef`], `(id_key, key_fields)`,
/// or legacy inline `NurbsSurfacePatch` (`cvGrid`) for backward compatibility.
pub(super) fn resolve_surface_field(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    obj: &Value,
    ref_keys: &[&str],
    id_key: &str,
    key_fields: &[&str],
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    for &k in ref_keys {
        if let Some(v) = obj.get(k).filter(|v| !v.is_null()) {
            return resolve_surface_value(doc, eval, v, label);
        }
    }
    let built = build_flat_surface_ref(obj, id_key, key_fields)?;
    resolve_surface_input(doc, eval, &built, label)
}

/// Resolve a single JSON value as a canonical surface ref or legacy inline `NurbsSurfacePatch`.
pub(super) fn resolve_surface_value(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    value: &Value,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    if is_inline_surface_patch(value) {
        let patch: NurbsSurfacePatch =
            serde_json::from_value(value.clone()).map_err(|e| wire_err(label, e))?;
        return Ok(ResolvedSurfaceInput {
            patch,
            body: None,
            geom_ref: None,
        });
    }
    let sel = parse_entity_ref(value, label)?;
    resolve_surface_input(doc, eval, &sel, label)
}

/// Resolve a surface body/face from the Part document's evaluated entity table via `(FeatureId, ReferenceKey)`.
pub(super) fn resolve_surface_input(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    selector: &SurfacingEntityRef,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let (fid, face_index, resolved_key) =
        lookup::locate_surface_slot(doc, &evaluated, selector, label)?;
    let feat_name = lookup::feature_name(doc, fid, label)?;
    let geom_ref = SurfacingGeometryRef::SurfaceBody {
        feature: feat_name,
        feature_id: Some(fid),
        face_index,
        reference_key: Some(resolved_key),
    };
    let snap = doc.to_eval_snapshot();
    let (patch, body) =
        resolve_surface_body_ref(&snap, &geom_ref).map_err(|e| wire_err(label, e))?;
    Ok(ResolvedSurfaceInput {
        patch,
        body,
        geom_ref: Some(geom_ref),
    })
}

/// Resolve the latest live surface body in `doc`.
pub(super) fn resolve_latest_surface_input(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let Some(((fid, _), solid)) = evaluated.evaluation().ordered_body_slots().last() else {
        return Err(wire_err(label, "at least one existing surface body"));
    };
    let key = solid
        .body_reference_key(evaluated.scope(), evaluated.document_guid())
        .map(hex_key)
        .unwrap_or_default();
    let selector = SurfacingEntityRef {
        feature_id: fid.0,
        reference_key: key.clone(),
        body_key: key,
        sketch_index: None,
        entity_id: 0,
    };
    resolve_surface_input(doc, eval, &selector, label)
}

/// Resolve a JSON value as a canonical curve ref or legacy inline `NurbsCurve3D`.
pub(super) fn resolve_curve_value(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    value: &Value,
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    if is_inline_curve(value) {
        let curve: NurbsCurve3D =
            serde_json::from_value(value.clone()).map_err(|e| wire_err(label, e))?;
        return Ok(ResolvedCurveInput {
            curve,
            geom_ref: None,
        });
    }
    let sel = parse_entity_ref(value, label)?;
    resolve_curve_input(doc, eval, &sel, label)
}

/// Resolve a required curve field from the first present key in `keys`.
pub(super) fn resolve_required_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
    keys: &[&str],
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    resolve_optional_curve(doc, eval, p, keys, label)?
        .ok_or_else(|| wire_err(label, "SurfacingEntityRef"))
}

/// Resolve an optional curve field from the first present key in `keys`.
pub(super) fn resolve_optional_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
    keys: &[&str],
    label: &str,
) -> Result<Option<ResolvedCurveInput>, DomainError> {
    for &k in keys {
        if let Some(v) = p.get(k).filter(|v| !v.is_null()) {
            return resolve_curve_value(doc, eval, v, label).map(Some);
        }
    }
    Ok(None)
}

/// Resolve a 3D curve from a sketch `(sketchIndex, entityId)` or Part feature `(FeatureId, ReferenceKey)`.
pub(super) fn resolve_curve_input(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    selector: &SurfacingEntityRef,
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    if let Some(sk_idx) = selector.sketch_index.as_deref().copied() {
        return lookup::resolve_sketch_curve_input(doc, sk_idx, selector.entity_id, label);
    }
    let evaluated = eval.evaluate(doc)?;
    let (fid, edge_index, resolved_key) =
        lookup::locate_curve_slot(doc, &evaluated, selector, label)?;
    let feat_name = lookup::feature_name(doc, fid, label)?;
    let geom_ref = SurfacingGeometryRef::ModelEdge {
        feature: feat_name,
        feature_id: Some(fid),
        edge_index,
        reference_key: Some(resolved_key),
    };
    let snap = doc.to_eval_snapshot();
    let curve = resolve_curve_ref(&snap, &geom_ref).map_err(|e| wire_err(label, e))?;
    Ok(ResolvedCurveInput {
        curve,
        geom_ref: Some(geom_ref),
    })
}

/// Parse an optional length number or parameter expression into working units (cm).
pub(super) fn parse_scalar_length(
    doc: &PartDocument,
    p: &Value,
    key: &str,
    default: f64,
) -> Result<f64, DomainError> {
    let Some(v) = p.get(key).filter(|v| !v.is_null()) else {
        return Ok(default);
    };
    parse_length_value(doc, v, key)
}

/// Parse a required length number or parameter expression into working units (cm).
pub(super) fn parse_length_value(
    doc: &PartDocument,
    v: &Value,
    label: &str,
) -> Result<f64, DomainError> {
    if let Some(n) = v.as_f64() {
        return Ok(n);
    }
    let expr = v
        .as_str()
        .ok_or_else(|| wire_err(label, "number or length expression"))?;
    let mut qty = doc
        .parameters()
        .evaluate_expression(expr.trim())
        .map_err(|e| wire_err(label, e))?;
    if qty.dimension == Dimension::Unitless {
        qty = doc
            .parameters()
            .units()
            .from_preferred(qty.value, Dimension::Length);
    }
    Ok(qty.value)
}

/// Parse an optional unitless number or parameter expression.
pub(super) fn parse_scalar_number(
    doc: &PartDocument,
    p: &Value,
    key: &str,
    default: f64,
    label: &str,
) -> Result<f64, DomainError> {
    let Some(v) = p.get(key).filter(|v| !v.is_null()) else {
        return Ok(default);
    };
    if let Some(n) = v.as_f64() {
        return Ok(n);
    }
    let expr = v
        .as_str()
        .ok_or_else(|| wire_err(label, "number or scalar expression"))?;
    if expr.trim().is_empty() {
        return Ok(default);
    }
    doc.parameters()
        .evaluate_expression(expr.trim())
        .map(|q| q.value)
        .map_err(|e| wire_err(label, e))
}

pub(super) fn opt_name(p: &Value) -> Option<String> {
    opt_str(p, "name").map(str::to_owned)
}

pub(super) fn opt_str<'a>(p: &'a Value, key: &str) -> Option<&'a str> {
    p.get(key).and_then(Value::as_str)
}

pub(super) fn opt_f64(p: &Value, key: &str) -> Option<f64> {
    p.get(key).and_then(Value::as_f64)
}

pub(super) fn opt_bool(p: &Value, key: &str) -> Option<bool> {
    p.get(key).and_then(Value::as_bool)
}

pub(super) fn opt_usize(p: &Value, key: &str) -> Option<usize> {
    p.get(key)
        .and_then(Value::as_u64)
        .and_then(|v| usize::try_from(v).ok())
}

pub(super) fn opt_vec3(p: &Value, key: &str) -> Option<[f64; 3]> {
    let arr = p.get(key)?.as_array()?;
    if arr.len() != 3 {
        return None;
    }
    Some([arr[0].as_f64()?, arr[1].as_f64()?, arr[2].as_f64()?])
}

pub(super) fn opt_serde<T: DeserializeOwned>(p: &Value, key: &str) -> Option<T> {
    let v = p.get(key).filter(|v| !v.is_null())?;
    serde_json::from_value(v.clone()).ok()
}

fn has_entity_ref_keys(v: &Value) -> bool {
    v.get("featureId").is_some()
        || v.get("referenceKey").is_some()
        || v.get("bodyKey").is_some()
        || v.get("sketchIndex").is_some()
}

fn is_inline_surface_patch(v: &Value) -> bool {
    v.get("cvGrid").is_some() && !has_entity_ref_keys(v)
}

fn is_inline_curve(v: &Value) -> bool {
    v.get("controlPoints").is_some() && !has_entity_ref_keys(v)
}

fn build_flat_surface_ref(
    obj: &Value,
    id_key: &str,
    key_fields: &[&str],
) -> Result<SurfacingEntityRef, DomainError> {
    let feature_id = obj.get(id_key).and_then(Value::as_u64).unwrap_or(0);
    let (reference_key, body_key) = extract_flat_keys(obj, key_fields);
    let built = SurfacingEntityRef {
        feature_id,
        reference_key,
        body_key,
        sketch_index: None,
        entity_id: 0,
    };
    if is_empty_ref(&built) {
        return Err(wire_err(
            id_key,
            "SurfacingEntityRef or (featureId, referenceKey/bodyKey)",
        ));
    }
    Ok(built)
}

fn extract_flat_keys(obj: &Value, key_fields: &[&str]) -> (String, String) {
    let mut reference_key = String::new();
    let mut body_key = String::new();
    for &kf in key_fields {
        let Some(s) = obj.get(kf).and_then(Value::as_str).map(str::trim) else {
            continue;
        };
        if s.is_empty() {
            continue;
        }
        if kf.to_ascii_lowercase().contains("body") {
            body_key = s.to_owned();
        } else if reference_key.is_empty() {
            reference_key = s.to_owned();
        }
    }
    (reference_key, body_key)
}

fn is_empty_ref(r: &SurfacingEntityRef) -> bool {
    r.feature_id == 0
        && r.reference_key.trim().is_empty()
        && r.body_key.trim().is_empty()
        && r.sketch_index.is_none()
}

pub(super) fn resolve_target_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    resolve_surface_field(
        doc,
        eval,
        p,
        &["baseRef", "targetRef", "baseSurface"],
        "targetFeatureId",
        &["targetFaceKey", "targetBodyKey", "referenceKey", "bodyKey"],
        label,
    )
}

pub(super) fn single_body_refs(geom_ref: Option<SurfacingGeometryRef>) -> SurfacingInputRefs {
    SurfacingInputRefs {
        body_refs: collect_refs([geom_ref]),
        ..Default::default()
    }
}
