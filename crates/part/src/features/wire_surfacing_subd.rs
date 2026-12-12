// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F10 Subdivision (SubD) modeling and SubD-to-NURBS conversion (#4257).

use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SubdEdgeCrease, SurfacingOperation, freeform_to_subd_cage},
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing::finalize_surfacing_feature,
        wire_surfacing_refs::{opt_name, opt_serde, opt_str, opt_usize},
    },
};
use oblikovati_foundation::DomainError;
use serde_json::Value;
use std::collections::BTreeMap;

/// Parse `features.add` for F10 SubD kinds (`subdSurface`, `surfaceFromSubdiv`,
/// `convertFreeformToNurbs`).
pub(crate) fn wire_add_surfacing_subd(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op) = match kind {
        "subdSurface" => parse_subd_surface(p)?,
        "surfaceFromSubdiv" | "convertFreeformToNurbs" => parse_convert_freeform(doc, kind, p)?,
        other => {
            return Err(wire_err(
                "surfacing subd kind",
                format!("subdSurface|surfaceFromSubdiv|convertFreeformToNurbs, got {other:?}"),
            ));
        }
    };
    finalize_surfacing_feature(doc, kind, requested, op)
}

fn parse_subd_surface(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let vertices: Vec<[f64; 3]> = req_json_field(p, "vertices", "subdSurface")?;
    let faces: Vec<Vec<usize>> = req_json_field(p, "faces", "subdSurface")?;
    build_validated_subd_op("subdSurface", p, vertices, faces)
}

fn parse_convert_freeform(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let vertices: Vec<[f64; 3]> = opt_serde(p, "vertices").unwrap_or_default();
    let faces: Vec<Vec<usize>> = opt_serde(p, "faces").unwrap_or_default();
    let (vertices, faces) = if !vertices.is_empty() && !faces.is_empty() {
        (vertices, faces)
    } else {
        resolve_freeform_cage(doc, kind, p)?
    };
    build_validated_subd_op(kind, p, vertices, faces)
}

fn build_validated_subd_op(
    kind: &str,
    p: &Value,
    vertices: Vec<[f64; 3]>,
    faces: Vec<Vec<usize>>,
) -> Result<(Option<String>, SurfacingOperation), DomainError> {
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
    let op = SurfacingOperation::SubdSurface {
        vertices,
        faces,
        subdiv_levels,
        edge_creases,
        vertex_creases,
    };
    Ok((opt_name(p), op))
}

fn resolve_freeform_cage(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(Vec<[f64; 3]>, Vec<Vec<usize>>), DomainError> {
    let name = opt_str(p, "freeformFeature")
        .or_else(|| opt_str(p, "sourceFeature"))
        .or_else(|| opt_str(p, "feature"))
        .ok_or_else(|| wire_err(kind, "freeformFeature name or vertices+faces cage"))?;
    let def = find_freeform_feature(doc, kind, name)?;
    let cage =
        freeform_to_subd_cage(&doc.to_eval_snapshot(), def).map_err(|e| wire_err(kind, e))?;
    Ok((cage.vertices, cage.faces))
}

fn find_freeform_feature<'a>(
    doc: &'a PartDocument,
    kind: &str,
    name: &str,
) -> Result<&'a crate::feature::freeform::FreeformDefinition, DomainError> {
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
    Ok(def)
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
    for crease in edge_creases {
        if !crease.sharpness.is_finite() || !(0.0..=1.0).contains(&crease.sharpness) {
            return Err(wire_err(
                format!("{kind}.edgeCreases"),
                format!("sharpness in [0.0, 1.0], got {}", crease.sharpness),
            ));
        }
    }
    for (&v, &sharpness) in vertex_creases {
        if v >= vert_count || !sharpness.is_finite() || !(0.0..=1.0).contains(&sharpness) {
            return Err(wire_err(
                format!("{kind}.vertexCreases"),
                format!("valid vertex index with sharpness in [0.0, 1.0], got {v}:{sharpness}"),
            ));
        }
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
