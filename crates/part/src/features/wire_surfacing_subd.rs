// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F10 Subdivision (SubD) modeling and SubD-to-NURBS conversion (#4257, #4261).
//! When a canonical `(FeatureId, ReferenceKey)` / `SurfacingEntityRef` or Freeform target is
//! provided, handlers record `reads()` provenance and supersede the consumed target body in place.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            SubdEdgeCrease, SurfacingGeometryRef, SurfacingOperation, freeform_to_subd_cage,
            patch_to_quad_cage,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            finalize_with_refs, has_target_surface_ref, opt_name, opt_serde, opt_str, opt_usize,
            resolve_surface_input, resolve_target_surface, single_body_refs,
        },
    },
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::DomainError;
use serde_json::Value;
use std::collections::BTreeMap;

type SubdCageTuple = (Vec<[f64; 3]>, Vec<Vec<usize>>);
type SubdCageWithRef = (Vec<[f64; 3]>, Vec<Vec<usize>>, Option<SurfacingGeometryRef>);

/// Parse `features.add` for F10 SubD kinds (`subdSurface`, `surfaceFromSubdiv`,
/// `convertFreeformToNurbs`).
pub(crate) fn wire_add_surfacing_subd(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (vertices, faces, geom_ref) = match kind {
        "subdSurface" => resolve_subd_surface_input(doc, eval, p)?,
        "surfaceFromSubdiv" | "convertFreeformToNurbs" => {
            resolve_convert_freeform_input(doc, eval, kind, p)?
        }
        other => {
            return Err(wire_err(
                "surfacing subd kind",
                format!("subdSurface|surfaceFromSubdiv|convertFreeformToNurbs, got {other:?}"),
            ));
        }
    };
    let op = build_validated_subd_op(kind, p, vertices, faces)?;
    finalize_with_refs(doc, kind, opt_name(p), op, single_body_refs(geom_ref))
}

fn resolve_subd_surface_input(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<SubdCageWithRef, DomainError> {
    if has_target_surface_ref(p) {
        return resolve_target_subd_cage(doc, eval, "subdSurface", p);
    }
    let vertices: Vec<[f64; 3]> = req_json_field(p, "vertices", "subdSurface")?;
    let faces: Vec<Vec<usize>> = req_json_field(p, "faces", "subdSurface")?;
    Ok((vertices, faces, None))
}

fn resolve_convert_freeform_input(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<SubdCageWithRef, DomainError> {
    if has_target_surface_ref(p)
        || p.get("id")
            .and_then(Value::as_u64)
            .is_some_and(|id| id != 0)
    {
        return resolve_target_subd_cage(doc, eval, kind, p);
    }
    if let Some(name) = opt_freeform_name(p) {
        return resolve_named_freeform_cage(doc, kind, name);
    }
    resolve_inline_subd_cage(p, kind)
}

fn resolve_inline_subd_cage(p: &Value, kind: &str) -> Result<SubdCageWithRef, DomainError> {
    let vertices: Vec<[f64; 3]> = opt_serde(p, "vertices").unwrap_or_default();
    let faces: Vec<Vec<usize>> = opt_serde(p, "faces").unwrap_or_default();
    if vertices.is_empty() || faces.is_empty() {
        return Err(wire_err(
            kind,
            "targetRef/targetFeatureId, freeformFeature name, or vertices+faces cage",
        ));
    }
    Ok((vertices, faces, None))
}

fn resolve_target_subd_cage(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<SubdCageWithRef, DomainError> {
    let resolved = if has_target_surface_ref(p) {
        resolve_target_surface(doc, eval, p, kind)?
    } else {
        let id = p.get("id").and_then(Value::as_u64).unwrap_or(0);
        let sel = SurfacingEntityRef {
            feature_id: id,
            ..Default::default()
        };
        resolve_surface_input(doc, eval, &sel, kind)?
    };
    let (vertices, faces) =
        extract_cage_from_target(doc, resolved.geom_ref.as_ref(), &resolved.patch, kind)?;
    Ok((vertices, faces, resolved.geom_ref))
}

fn extract_cage_from_target(
    doc: &PartDocument,
    geom_ref: Option<&SurfacingGeometryRef>,
    patch: &crate::surfacing::primary_surfaces::NurbsSurfacePatch,
    kind: &str,
) -> Result<SubdCageTuple, DomainError> {
    if let Some(fid) = geom_ref.and_then(SurfacingGeometryRef::bound_feature_id)
        && let Ok(rec) = doc.features().get(fid)
        && let Some(cage) = extract_cage_from_feature(doc, fid, rec.definition(), kind)?
    {
        return Ok(cage);
    }
    patch_to_quad_cage(patch).map_err(|e| wire_err(kind, e))
}

fn extract_cage_from_feature(
    doc: &PartDocument,
    fid: FeatureId,
    def: &PartFeatureDefinition,
    kind: &str,
) -> Result<Option<SubdCageTuple>, DomainError> {
    match def {
        PartFeatureDefinition::Freeform(ff) => {
            let cage = freeform_to_subd_cage(&doc.to_eval_snapshot(), ff)
                .map_err(|e| wire_err(kind, e))?;
            Ok(Some((cage.vertices, cage.faces)))
        }
        PartFeatureDefinition::Surfacing(s) => {
            let snap = doc.to_eval_snapshot();
            let op = s
                .resolve_with_snapshot(&snap, Some(fid))
                .unwrap_or_else(|_| s.operation().clone());
            match op {
                SurfacingOperation::SubdSurface {
                    vertices, faces, ..
                } => Ok(Some((vertices, faces))),
                _ => Ok(None),
            }
        }
        _ => Ok(None),
    }
}

fn opt_freeform_name(p: &Value) -> Option<&str> {
    opt_str(p, "freeformFeature")
        .or_else(|| opt_str(p, "sourceFeature"))
        .or_else(|| opt_str(p, "feature"))
}

fn resolve_named_freeform_cage(
    doc: &PartDocument,
    kind: &str,
    name: &str,
) -> Result<SubdCageWithRef, DomainError> {
    let record = doc
        .features()
        .features()
        .iter()
        .find(|f| f.name() == name)
        .ok_or_else(|| wire_err(kind, format!("existing Freeform feature {name:?}")))?;
    let PartFeatureDefinition::Freeform(def) = record.definition() else {
        return Err(wire_err(
            kind,
            format!("Freeform feature, but {name:?} is not Freeform"),
        ));
    };
    let cage =
        freeform_to_subd_cage(&doc.to_eval_snapshot(), def).map_err(|e| wire_err(kind, e))?;
    let geom_ref = SurfacingGeometryRef::SurfaceBody {
        feature: record.name().to_owned(),
        feature_id: Some(record.id()),
        face_index: 0,
        reference_key: None,
    };
    Ok((cage.vertices, cage.faces, Some(geom_ref)))
}

fn build_validated_subd_op(
    kind: &str,
    p: &Value,
    vertices: Vec<[f64; 3]>,
    faces: Vec<Vec<usize>>,
) -> Result<SurfacingOperation, DomainError> {
    let subdiv_levels = opt_usize(p, "subdivLevels").unwrap_or(1);
    let edge_creases: Vec<SubdEdgeCrease> = parse_opt_field(p, "edgeCreases", kind)?;
    let vertex_creases: BTreeMap<usize, f64> = parse_opt_field(p, "vertexCreases", kind)?;
    validate_subd_params(
        kind,
        &vertices,
        &faces,
        subdiv_levels,
        &edge_creases,
        &vertex_creases,
    )?;
    Ok(SurfacingOperation::SubdSurface {
        vertices,
        faces,
        subdiv_levels,
        edge_creases,
        vertex_creases,
    })
}

fn validate_subd_params(
    kind: &str,
    vertices: &[[f64; 3]],
    faces: &[Vec<usize>],
    subdiv_levels: usize,
    edge_creases: &[SubdEdgeCrease],
    vertex_creases: &BTreeMap<usize, f64>,
) -> Result<(), DomainError> {
    if vertices.len() < 3 || faces.is_empty() {
        return Err(wire_err(kind, "at least 3 vertices and 1 face"));
    }
    if subdiv_levels > 4 {
        return Err(wire_err(
            format!("{kind}.subdivLevels"),
            format!("0..=4, got {subdiv_levels}"),
        ));
    }
    if vertices.iter().flatten().any(|v| !v.is_finite()) {
        return Err(wire_err(kind, "finite vertex coordinates"));
    }
    validate_creases(kind, vertices.len(), edge_creases, vertex_creases)
}

fn validate_creases(
    kind: &str,
    vert_count: usize,
    edge_creases: &[SubdEdgeCrease],
    vertex_creases: &BTreeMap<usize, f64>,
) -> Result<(), DomainError> {
    for c in edge_creases {
        validate_sharpness(kind, "edgeCreases", c.sharpness)?;
    }
    for (&v, &sharpness) in vertex_creases {
        if v >= vert_count {
            return Err(wire_err(
                format!("{kind}.vertexCreases"),
                format!("vertex index < {vert_count}, got {v}"),
            ));
        }
        validate_sharpness(kind, "vertexCreases", sharpness)?;
    }
    Ok(())
}

fn validate_sharpness(kind: &str, field: &str, sharpness: f64) -> Result<(), DomainError> {
    if !sharpness.is_finite() || !(0.0..=1.0).contains(&sharpness) {
        return Err(wire_err(
            format!("{kind}.{field}"),
            format!("sharpness in [0.0, 1.0], got {sharpness}"),
        ));
    }
    Ok(())
}

fn req_json_field<T: serde::de::DeserializeOwned>(
    p: &Value,
    key: &str,
    kind: &str,
) -> Result<T, DomainError> {
    let val = p
        .get(key)
        .filter(|v| !v.is_null())
        .ok_or_else(|| wire_err(kind, key))?;
    serde_json::from_value(val.clone()).map_err(|e| wire_err(format!("{kind}.{key}"), e))
}

fn parse_opt_field<T: Default + serde::de::DeserializeOwned>(
    p: &Value,
    key: &str,
    kind: &str,
) -> Result<T, DomainError> {
    let Some(val) = p.get(key).filter(|v| !v.is_null()) else {
        return Ok(T::default());
    };
    serde_json::from_value(val.clone()).map_err(|e| wire_err(format!("{kind}.{key}"), e))
}
