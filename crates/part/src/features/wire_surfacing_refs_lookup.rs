// SPDX-License-Identifier: GPL-2.0-only
//! Evaluated entity-table lookup and scalar-expression helpers for surfacing wire handlers (#4261).

use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingGeometryRef, resolve_curve_ref, sketch2d_curves},
    },
    features::wire_helpers::wire_err,
    kernel::{NamedSolid, body_queries::hex_key},
    sketch::SketchPlane,
    surfacing::ContinuityOrder,
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::{Dimension, DomainError};

use super::ResolvedCurveInput;

pub(super) fn feature_name(
    doc: &PartDocument,
    fid: FeatureId,
    label: &str,
) -> Result<String, DomainError> {
    doc.features()
        .get(fid)
        .map(|f| f.name().to_owned())
        .map_err(|_| wire_err(label, format!("existing featureId {}", fid.0)))
}

pub(super) fn locate_surface_slot(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    selector: &SurfacingEntityRef,
    label: &str,
) -> Result<(FeatureId, usize, String), DomainError> {
    let want_key = primary_key(selector);
    if !want_key.is_empty() {
        return find_surface_by_key(doc, evaluated, selector.feature_id, want_key, label);
    }
    locate_surface_by_feature_id(doc, evaluated, selector.feature_id, label)
}

fn locate_surface_by_feature_id(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    feature_id: u64,
    label: &str,
) -> Result<(FeatureId, usize, String), DomainError> {
    if feature_id == 0 {
        return Err(wire_err(
            label,
            "non-zero featureId or referenceKey/bodyKey",
        ));
    }
    let fid = FeatureId(feature_id);
    let _ = feature_name(doc, fid, label)?;
    Ok((
        fid,
        0,
        body_key_for_feature(evaluated, fid).unwrap_or_default(),
    ))
}

fn find_surface_by_key(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    expected_fid: u64,
    want_key: &str,
    label: &str,
) -> Result<(FeatureId, usize, String), DomainError> {
    for ((fid, _), solid) in evaluated.evaluation().ordered_body_slots() {
        if let Some(face_idx) = match_surface_solid(evaluated, solid, want_key) {
            verify_feature_match(doc, fid, expected_fid, label)?;
            return Ok((fid, face_idx, want_key.to_ascii_lowercase()));
        }
    }
    Err(wire_err(
        label,
        format!("existing surface referenceKey/bodyKey {want_key:?}"),
    ))
}

fn match_surface_solid(evaluated: &EvaluatedPart, solid: &NamedSolid, want: &str) -> Option<usize> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    if solid
        .body_reference_key(scope, guid)
        .is_ok_and(|k| hex_key(k).eq_ignore_ascii_case(want))
    {
        return Some(0);
    }
    let faces = solid.face_reference_keys(scope, guid).ok()?;
    faces
        .iter()
        .position(|k| hex_key(k).eq_ignore_ascii_case(want))
}

pub(super) fn locate_curve_slot(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    selector: &SurfacingEntityRef,
    label: &str,
) -> Result<(FeatureId, usize, String), DomainError> {
    let want_key = primary_key(selector);
    if !want_key.is_empty() {
        return find_curve_by_key(doc, evaluated, selector.feature_id, want_key, label);
    }
    locate_curve_by_feature_id(doc, evaluated, selector, label)
}

fn locate_curve_by_feature_id(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    selector: &SurfacingEntityRef,
    label: &str,
) -> Result<(FeatureId, usize, String), DomainError> {
    if selector.feature_id == 0 {
        return Err(wire_err(
            label,
            "non-zero featureId, referenceKey, or sketchIndex",
        ));
    }
    let fid = FeatureId(selector.feature_id);
    let _ = feature_name(doc, fid, label)?;
    let key = body_key_for_feature(evaluated, fid).unwrap_or_default();
    let edge_idx = usize::try_from(selector.entity_id).unwrap_or(0);
    Ok((fid, edge_idx, key))
}

fn find_curve_by_key(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    expected_fid: u64,
    want_key: &str,
    label: &str,
) -> Result<(FeatureId, usize, String), DomainError> {
    for ((fid, _), solid) in evaluated.evaluation().ordered_body_slots() {
        if let Some(idx) = match_curve_solid(evaluated, solid, want_key) {
            verify_feature_match(doc, fid, expected_fid, label)?;
            return Ok((fid, idx, want_key.to_ascii_lowercase()));
        }
    }
    Err(wire_err(
        label,
        format!("existing curve/edge referenceKey {want_key:?}"),
    ))
}

fn match_curve_solid(evaluated: &EvaluatedPart, solid: &NamedSolid, want: &str) -> Option<usize> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    if solid
        .body_reference_key(scope, guid)
        .is_ok_and(|k| hex_key(k).eq_ignore_ascii_case(want))
    {
        return Some(0);
    }
    let edges = solid.edge_reference_keys(scope, guid).ok()?;
    edges
        .iter()
        .position(|k| hex_key(k).eq_ignore_ascii_case(want))
}

pub(crate) fn resolve_sketch_curve_input(
    doc: &PartDocument,
    sketch_index: i64,
    entity_id: u64,
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    let (sketch, sid) =
        lookup_sketch_by_index(doc, parse_sketch_index(sketch_index, label)?, label)?;
    let geom_ref = SurfacingGeometryRef::SketchCurve {
        sketch,
        sketch_id: Some(sid),
        entity_index: usize::try_from(entity_id).ok(),
        reference_key: stable_curve_key(doc, sid, entity_id),
    };
    let snap = doc.to_eval_snapshot();
    let curve = resolve_curve_ref(&snap, &geom_ref).map_err(|e| wire_err(label, e))?;
    Ok(ResolvedCurveInput {
        curve,
        geom_ref: Some(geom_ref),
    })
}

/// The entity of a 2D curve number. A 3D sketch has only the number.
fn stable_curve_key(
    doc: &PartDocument,
    sketch: crate::document_sketch::DocumentSketchId,
    number: u64,
) -> Option<String> {
    let sketch = doc.sketches().get(sketch).ok()?;
    let curves = sketch2d_curves(sketch.geometry(), SketchPlane::xy()).ok()?;
    let (entity, _) = curves.get(usize::try_from(number).ok()?)?;
    Some(format!("entity/{}", entity.0))
}

fn parse_sketch_index(raw: i64, label: &str) -> Result<usize, DomainError> {
    usize::try_from(raw)
        .map_err(|_| wire_err(label, format!("non-negative sketchIndex, got {raw}")))
}

fn lookup_sketch_by_index(
    doc: &PartDocument,
    idx: usize,
    label: &str,
) -> Result<(String, crate::document_sketch::DocumentSketchId), DomainError> {
    let raw_id = idx as u64;
    let sketches = doc.sketches().sketches();
    if let Some(sk) = sketches
        .iter()
        .find(|s| s.id().0 == raw_id)
        .or_else(|| sketches.get(idx))
    {
        return Ok((sk.name().to_owned(), sk.id()));
    }
    let spatial = doc.sketches().spatial_sketches();
    let sp = spatial
        .iter()
        .find(|s| s.id().0 == raw_id)
        .or_else(|| idx.checked_sub(sketches.len()).and_then(|i| spatial.get(i)))
        .ok_or_else(|| wire_err(label, format!("existing sketchIndex {idx}")))?;
    Ok((sp.name().unwrap_or("").to_owned(), sp.id()))
}

fn primary_key(r: &SurfacingEntityRef) -> &str {
    let rk = r.reference_key.trim();
    if !rk.is_empty() {
        return rk;
    }
    r.body_key.trim()
}

pub(super) fn body_key_for_feature(evaluated: &EvaluatedPart, fid: FeatureId) -> Option<String> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    evaluated
        .evaluation()
        .ordered_body_slots()
        .find(|((slot_fid, _), _)| *slot_fid == fid)
        .and_then(|(_, solid)| solid.body_reference_key(scope, guid).ok())
        .map(hex_key)
}

fn verify_feature_match(
    doc: &PartDocument,
    resolved: FeatureId,
    expected_fid: u64,
    label: &str,
) -> Result<(), DomainError> {
    if expected_fid == 0
        || resolved.0 == expected_fid
        || has_ancestor_target(doc, resolved, expected_fid)
    {
        return Ok(());
    }
    Err(wire_err(
        label,
        format!(
            "referenceKey owned by featureId {}, but requested featureId {expected_fid}",
            resolved.0
        ),
    ))
}

fn has_ancestor_target(doc: &PartDocument, start: FeatureId, expected_fid: u64) -> bool {
    let mut cursor = start;
    for _ in 0..32 {
        let Some(parent) = parent_target_feature(doc, cursor) else {
            return false;
        };
        if parent.0 == expected_fid {
            return true;
        }
        cursor = parent;
    }
    false
}

fn parent_target_feature(doc: &PartDocument, id: FeatureId) -> Option<FeatureId> {
    let feat = doc.features().get(id).ok()?;
    let PartFeatureDefinition::Surfacing(def) = feat.definition() else {
        return None;
    };
    def.in_place_target_feature_id()
}

/// Evaluate a required unitless scalar expression string against `doc.parameters()`.
pub(in crate::features) fn eval_scalar_expr(
    doc: &PartDocument,
    raw: &str,
    label: &str,
) -> Result<f64, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(wire_err(label, "non-empty finite scalar expression"));
    }
    let val = doc
        .parameters()
        .evaluate_expression(trimmed)
        .map(|q| q.value)
        .map_err(|e| wire_err(label, e))?;
    if !val.is_finite() {
        return Err(wire_err(label, format!("finite scalar, got {val}")));
    }
    Ok(val)
}

/// Evaluate an optional unitless scalar expression string, falling back to `default` when blank.
pub(in crate::features) fn eval_scalar_expr_or(
    doc: &PartDocument,
    raw: &str,
    default: f64,
    label: &str,
) -> Result<f64, DomainError> {
    if raw.trim().is_empty() {
        return Ok(default);
    }
    eval_scalar_expr(doc, raw, label)
}

/// Evaluate a required length expression string into working units (cm).
pub(in crate::features) fn eval_length_expr(
    doc: &PartDocument,
    raw: &str,
    label: &str,
) -> Result<f64, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(wire_err(label, "non-empty finite length expression"));
    }
    let qty = doc
        .parameters()
        .evaluate_expression(trimmed)
        .map_err(|e| wire_err(label, e))?;
    Ok(length_quantity_cm(doc, qty))
}

fn length_quantity_cm(doc: &PartDocument, qty: crate::quantity::Quantity) -> f64 {
    if qty.dimension == Dimension::Unitless {
        return doc
            .parameters()
            .units()
            .from_preferred(qty.value, Dimension::Length)
            .value;
    }
    qty.value
}

/// Evaluate an optional length expression string, returning `default_cm` when blank.
pub(in crate::features) fn eval_length_expr_or(
    doc: &PartDocument,
    raw: &str,
    default_cm: f64,
    label: &str,
) -> Result<f64, DomainError> {
    if raw.trim().is_empty() {
        return Ok(default_cm);
    }
    eval_length_expr(doc, raw, label)
}

/// Parse a canonical continuity string (`"g0"`..`"g3"` or camelCase `ContinuityOrder`).
pub(in crate::features) fn parse_continuity_str(
    raw: &str,
    label: &str,
) -> Result<ContinuityOrder, DomainError> {
    match raw.trim() {
        "" | "g1" | "G1" | "tangent" | "g1Tangent" => Ok(ContinuityOrder::G1Tangent),
        "g0" | "G0" | "free" | "g0Position" => Ok(ContinuityOrder::G0Position),
        "g2" | "G2" | "curvature" | "continuous" | "g2Curvature" => {
            Ok(ContinuityOrder::G2Curvature)
        }
        "g3" | "G3" | "g3CurvatureRate" => Ok(ContinuityOrder::G3CurvatureRate),
        other => Err(wire_err(label, format!("g0|g1|g2|g3, got {other:?}"))),
    }
}

/// Convert canonical `Vec<Option<Vec<f64>>>` points into validated finite `[f64; 3]` coordinates.
pub(in crate::features) fn parse_canonical_points(
    raw: Option<Vec<Option<Vec<f64>>>>,
    label: &str,
) -> Result<Vec<[f64; 3]>, DomainError> {
    let items = raw.unwrap_or_default();
    items
        .into_iter()
        .enumerate()
        .map(|(idx, item)| parse_point3(item, idx, label))
        .collect()
}

fn parse_point3(item: Option<Vec<f64>>, idx: usize, label: &str) -> Result<[f64; 3], DomainError> {
    let coords = item.ok_or_else(|| wire_err(label, format!("point[{idx}] [x, y, z]")))?;
    if coords.len() != 3 || coords.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(
            label,
            format!("finite 3D point[{idx}] [x, y, z], got {coords:?}"),
        ));
    }
    Ok([coords[0], coords[1], coords[2]])
}
