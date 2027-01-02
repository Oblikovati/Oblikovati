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
    kernel::{
        NamedSolid,
        body_queries::{decode_hex_key, hex_key},
    },
    sketch::SketchPlane,
    surfacing::ContinuityOrder,
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::{Dimension, DomainError};
use std::collections::BTreeSet;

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

pub(in crate::features) fn locate_surface_slot(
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
    place_of_key(&solid.face_reference_keys(scope, guid).ok()?, want)
}

pub(in crate::features) fn locate_curve_slot(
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
    place_of_key(&solid.edge_reference_keys(scope, guid).ok()?, want)
}

/// The place of the key with the text `want`. A mesh has a face for each triangle, thus the search
/// compares bytes and makes no text of each key (#4405).
fn place_of_key(keys: &[Vec<u8>], want: &str) -> Option<usize> {
    let want = decode_hex_key(want).ok()?;
    keys.iter().position(|key| *key == want)
}

#[cfg(test)]
#[path = "wire_surfacing_refs_lookup_tests.rs"]
mod tests;

pub(crate) fn resolve_sketch_curve_input(
    doc: &PartDocument,
    sketch_index: i64,
    entity_id: u64,
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    let (sketch, sid) = lookup_sketch_by_index(doc, sketch_index, label)?;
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

/// The curve of the text `sketch:<id>/entity/<n>`, as a panel selects it; `None` for other text.
pub(crate) fn resolve_sketch_item(
    doc: &PartDocument,
    item: &str,
    label: &str,
) -> Option<Result<ResolvedCurveInput, DomainError>> {
    let (sketch, entity) = item.strip_prefix("sketch:")?.split_once("/entity/")?;
    let id = crate::document_sketch::DocumentSketchId(sketch.parse().ok()?);
    let entity: u64 = entity.parse().ok()?;
    Some(sketch_entity_curve(doc, id, entity, label))
}

fn sketch_entity_curve(
    doc: &PartDocument,
    id: crate::document_sketch::DocumentSketchId,
    entity: u64,
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    let geom_ref = sketch_entity_ref(doc, id, entity, label)?;
    let curve = resolve_curve_ref(&doc.to_eval_snapshot(), &geom_ref);
    Ok(ResolvedCurveInput {
        curve: curve.map_err(|e| wire_err(label, e))?,
        geom_ref: Some(geom_ref),
    })
}

fn sketch_entity_ref(
    doc: &PartDocument,
    id: crate::document_sketch::DocumentSketchId,
    entity: u64,
    label: &str,
) -> Result<SurfacingGeometryRef, DomainError> {
    let placed = doc.sketches().get(id).map_err(|e| wire_err(label, e))?;
    let curves = sketch2d_curves(placed.geometry(), SketchPlane::xy());
    let curves = curves.map_err(|e| wire_err(label, e))?;
    let number = curves.iter().position(|(curve, _)| curve.0 == entity);
    let expected = || format!("a curve of sketch {}, got entity {entity}", id.0);
    Ok(SurfacingGeometryRef::SketchCurve {
        sketch: placed.name().to_owned(),
        sketch_id: Some(id),
        entity_index: Some(number.ok_or_else(|| wire_err(label, expected()))?),
        reference_key: Some(format!("entity/{entity}")),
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

/// The name and the identity of a 2D or 3D sketch.
fn lookup_sketch_by_index(
    doc: &PartDocument,
    index: i64,
    label: &str,
) -> Result<(String, crate::document_sketch::DocumentSketchId), DomainError> {
    let sketches = doc.sketches();
    let id = sketches.at_path_index(index);
    let id = id.map_err(|cause| wire_err(label, cause))?;
    if let Ok(sketch) = sketches.get(id) {
        return Ok((sketch.name().to_owned(), id));
    }
    let mut spatial = sketches.spatial_sketches().iter();
    let name = spatial.find(|sketch| sketch.id() == id);
    let name = name.and_then(|sketch| sketch.name()).unwrap_or_default();
    Ok((name.to_owned(), id))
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

/// Whether the body of `expected_fid` became a body of `start`, also through other features.
fn has_ancestor_target(doc: &PartDocument, start: FeatureId, expected_fid: u64) -> bool {
    let (mut open, mut seen) = (vec![start], BTreeSet::from([start]));
    while let Some(id) = open.pop() {
        for source in replaced_features(doc, id) {
            if source.0 == expected_fid {
                return true;
            }
            if seen.insert(source) {
                open.push(source);
            }
        }
    }
    false
}

/// The features whose bodies `id` replaces: Attach takes the place of two (#4405).
fn replaced_features(doc: &PartDocument, id: FeatureId) -> Vec<FeatureId> {
    let feature = doc.features().get(id).ok();
    let Some(PartFeatureDefinition::Surfacing(def)) = feature.map(|found| found.definition())
    else {
        return Vec::new();
    };
    let sources = def.replacements();
    let sources = sources.filter_map(|(_, source)| source.bound_feature_id());
    let is_replaced = |source: &FeatureId| {
        let source = doc.features().get(*source);
        source.is_ok_and(|source| def.can_replace(source.definition()))
    };
    sources.filter(is_replaced).collect()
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
