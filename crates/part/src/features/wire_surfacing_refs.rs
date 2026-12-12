// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `(FeatureId, ReferenceKey)` and `(SketchIndex, EntityId)` input resolver
//! and shared JSON helpers for Part surfacing features (#4261).

#[path = "wire_surfacing_refs_lookup.rs"]
mod lookup;

pub(super) use lookup::{
    eval_length_expr, eval_scalar_expr, eval_scalar_expr_or, parse_canonical_points,
    parse_continuity_str, parse_length_value, parse_scalar_length, parse_scalar_number,
};

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        non_parametric_base::BrepBodyModel,
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingInputRefs,
            SurfacingOperation, resolve_curve_ref, resolve_surface_body_ref,
        },
    },
    features::wire_helpers::wire_err,
    kernel::body_queries::hex_key,
    surfacing::{NurbsCurve3D, primary_surfaces::NurbsSurfacePatch},
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::DomainError;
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
    finalize_with_curve_recipe(doc, kind, requested, op, input_refs, None)
}

/// Validate, bind IDs, attach an optional associative [`CurveEditRecipe`], and construct a surfacing feature.
pub(super) fn finalize_with_curve_recipe(
    doc: &PartDocument,
    kind: &str,
    requested: Option<String>,
    op: SurfacingOperation,
    input_refs: SurfacingInputRefs,
    curve_recipe: Option<CurveEditRecipe>,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let prefix = op.default_feature_prefix();
    let snap = doc.to_eval_snapshot();
    let mut def = SurfacingFeatureDefinition::new_with_refs(op, input_refs)
        .map_err(|e| wire_err(kind, e))?
        .with_bound_ids(&snap);
    if let Some(recipe) = curve_recipe {
        def = def.with_curve_edit_recipe(recipe);
    }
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

/// Resolve a surface field with canonical [`SurfacingEntityRef`] as the primary path.
///
/// Resolution order guarantees `reads()` provenance is never silently skipped when a parent
/// reference is supplied:
/// 1. Explicit `SurfacingEntityRef` object under `ref_keys` (containing `featureId`/`referenceKey`/`bodyKey`).
/// 2. Flat canonical `(id_key, key_fields)` fields (e.g. `targetFeatureId` + `targetFaceKey`/`targetBodyKey`).
/// 3. Standalone inline `NurbsSurfacePatch` (`cvGrid`) ONLY when no document parent ref is provided
///    (used for primitive/standalone authoring without an upstream feature to bind in `reads()`).
pub(super) fn resolve_surface_field(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    obj: &Value,
    ref_keys: &[&str],
    id_key: &str,
    key_fields: &[&str],
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    if let Some(v) = find_entity_ref_value(obj, ref_keys) {
        let sel = parse_entity_ref(v, label)?;
        return resolve_surface_input(doc, eval, &sel, label);
    }
    if let Ok(built) = build_flat_surface_ref(obj, id_key, key_fields) {
        return resolve_surface_input(doc, eval, &built, label);
    }
    if let Some(v) = first_non_null_key(obj, ref_keys) {
        return resolve_surface_value(doc, eval, v, label);
    }
    Err(wire_err(
        label,
        "canonical SurfacingEntityRef or (featureId, referenceKey/bodyKey)",
    ))
}

/// Resolve a single JSON value using canonical [`SurfacingEntityRef`] as the primary path.
///
/// Standalone inline `NurbsSurfacePatch` payloads (`cvGrid` with NO entity-ref keys) are accepted
/// strictly for self-contained primitive/standalone authoring that has no upstream document body
/// to bind in `reads()`. Any value carrying entity-ref keys always resolves through the evaluated
/// entity table and binds `geom_ref`.
pub(super) fn resolve_surface_value(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    value: &Value,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    if has_entity_ref_keys(value) {
        let sel = parse_entity_ref(value, label)?;
        return resolve_surface_input(doc, eval, &sel, label);
    }
    if value.get("cvGrid").is_some() {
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

/// Resolve a JSON value using canonical [`SurfacingEntityRef`] as the primary path.
///
/// Standalone inline `NurbsCurve3D` (`controlPoints` with NO entity-ref keys) applies only when
/// authoring from standalone geometry without an upstream document curve to record in `reads()`.
pub(super) fn resolve_curve_value(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    value: &Value,
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    if has_entity_ref_keys(value) {
        let sel = parse_entity_ref(value, label)?;
        return resolve_curve_input(doc, eval, &sel, label);
    }
    if value.get("controlPoints").is_some() {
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

pub(super) fn has_entity_ref_keys(v: &Value) -> bool {
    v.get("featureId").is_some()
        || v.get("referenceKey").is_some()
        || v.get("bodyKey").is_some()
        || v.get("sketchIndex").is_some()
}

fn find_entity_ref_value<'a>(obj: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter()
        .filter_map(|&k| obj.get(k))
        .find(|v| !v.is_null() && has_entity_ref_keys(v))
}

fn first_non_null_key<'a>(obj: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter()
        .filter_map(|&k| obj.get(k))
        .find(|v| !v.is_null())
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

pub(super) fn is_empty_ref(r: &SurfacingEntityRef) -> bool {
    r.feature_id == 0
        && r.reference_key.trim().is_empty()
        && r.body_key.trim().is_empty()
        && r.sketch_index.is_none()
}

/// Resolve canonical `(feature_id, reference_key, body_key)` first, falling back to `resolve_target_surface`.
pub(super) fn resolve_canonical_target_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
    feature_id: u64,
    reference_key: &str,
    body_key: &str,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let sel = SurfacingEntityRef {
        feature_id,
        reference_key: reference_key.trim().to_owned(),
        body_key: body_key.trim().to_owned(),
        sketch_index: None,
        entity_id: 0,
    };
    if !is_empty_ref(&sel) {
        return resolve_surface_input(doc, eval, &sel, label);
    }
    resolve_target_surface(doc, eval, p, label)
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

/// Return `true` when `p` supplies a canonical `(FeatureId, ReferenceKey)` or `SurfacingEntityRef` target.
pub(super) fn has_target_surface_ref(p: &Value) -> bool {
    let ref_keys = ["targetRef", "baseRef", "baseSurface"];
    let flat_keys = [
        "targetFeatureId",
        "targetFaceKey",
        "targetBodyKey",
        "referenceKey",
        "bodyKey",
    ];
    find_entity_ref_value(p, &ref_keys).is_some()
        || flat_keys
            .iter()
            .any(|k| p.get(k).is_some_and(|v| !v.is_null()))
}
