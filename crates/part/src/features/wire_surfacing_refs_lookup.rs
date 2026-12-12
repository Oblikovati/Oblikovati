// SPDX-License-Identifier: GPL-2.0-only
//! Evaluated entity-table lookup helpers for surfacing wire reference resolution (#4261).

use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingGeometryRef, resolve_curve_ref},
    },
    features::wire_helpers::wire_err,
    kernel::{NamedSolid, body_queries::hex_key},
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::DomainError;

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
    if selector.feature_id == 0 {
        return Err(wire_err(
            label,
            "non-zero featureId or referenceKey/bodyKey",
        ));
    }
    let fid = FeatureId(selector.feature_id);
    let _ = feature_name(doc, fid, label)?;
    let key = body_key_for_feature(evaluated, fid).unwrap_or_default();
    Ok((fid, 0, key))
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
    let scope = evaluated.scope();
    let guid = evaluated.document_guid();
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

pub(super) fn resolve_sketch_curve_input(
    doc: &PartDocument,
    sketch_index: i64,
    entity_id: u64,
    label: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    let idx = usize::try_from(sketch_index).map_err(|_| {
        wire_err(
            label,
            format!("non-negative sketchIndex, got {sketch_index}"),
        )
    })?;
    let (name, sid) = lookup_sketch_by_index(doc, idx, label)?;
    let geom_ref = SurfacingGeometryRef::SketchCurve {
        sketch: name,
        sketch_id: Some(sid),
        entity_index: usize::try_from(entity_id).ok(),
        reference_key: None,
    };
    let snap = doc.to_eval_snapshot();
    let curve = resolve_curve_ref(&snap, &geom_ref).map_err(|e| wire_err(label, e))?;
    Ok(ResolvedCurveInput {
        curve,
        geom_ref: Some(geom_ref),
    })
}

fn lookup_sketch_by_index(
    doc: &PartDocument,
    idx: usize,
    label: &str,
) -> Result<(String, crate::document_sketch::DocumentSketchId), DomainError> {
    let count_2d = doc.sketches().sketches().len();
    if let Some(sk) = doc.sketches().sketches().get(idx) {
        return Ok((sk.name().to_owned(), sk.id()));
    }
    let sp = doc
        .sketches()
        .spatial_sketches()
        .get(idx - count_2d)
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

fn body_key_for_feature(evaluated: &EvaluatedPart, fid: FeatureId) -> Option<String> {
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
        let Ok(feat) = doc.features().get(cursor) else {
            return false;
        };
        let PartFeatureDefinition::Surfacing(def) = feat.definition() else {
            return false;
        };
        let Some(parent) = def.in_place_target_feature_id() else {
            return false;
        };
        if parent.0 == expected_fid {
            return true;
        }
        cursor = parent;
    }
    false
}
