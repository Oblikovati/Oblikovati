// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F10 Subdivision (SubD) modeling and SubD-to-NURBS conversion (#4257).

use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SubdEdgeCrease, SurfacingOperation, freeform_to_subd_cage},
    },
    features::{wire_helpers::wire_err, wire_surfacing::finalize_surfacing_feature},
};
use oblikovati_foundation::DomainError;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

fn default_subdiv_levels() -> usize {
    1
}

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
    let args: SubdSurfaceWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("subdSurface", e))?;
    validate_subd_params(
        "subdSurface",
        &args.vertices,
        &args.faces,
        args.subdiv_levels,
        &args.edge_creases,
        &args.vertex_creases,
    )?;
    Ok((
        args.name,
        SurfacingOperation::SubdSurface {
            vertices: args.vertices,
            faces: args.faces,
            subdiv_levels: args.subdiv_levels,
            edge_creases: args.edge_creases,
            vertex_creases: args.vertex_creases,
        },
    ))
}

fn parse_convert_freeform(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: ConvertFreeformWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(kind, e))?;
    if !args.vertices.is_empty() && !args.faces.is_empty() {
        validate_subd_params(
            kind,
            &args.vertices,
            &args.faces,
            args.subdiv_levels,
            &args.edge_creases,
            &args.vertex_creases,
        )?;
        return Ok((
            args.name,
            SurfacingOperation::SubdSurface {
                vertices: args.vertices,
                faces: args.faces,
                subdiv_levels: args.subdiv_levels,
                edge_creases: args.edge_creases,
                vertex_creases: args.vertex_creases,
            },
        ));
    }
    let feature_name = args
        .freeform_feature
        .or(args.source_feature)
        .or(args.feature)
        .ok_or_else(|| wire_err(kind, "freeformFeature name or vertices+faces cage"))?;
    let record = doc
        .features()
        .features()
        .iter()
        .find(|f| f.name() == feature_name)
        .ok_or_else(|| wire_err(kind, format!("existing Freeform feature {feature_name:?}")))?;
    let PartFeatureDefinition::Freeform(def) = record.definition() else {
        return Err(wire_err(
            kind,
            format!("Freeform feature, but {feature_name:?} is not Freeform"),
        ));
    };
    let snapshot = doc.to_eval_snapshot();
    let cage = freeform_to_subd_cage(&snapshot, def).map_err(|e| wire_err(kind, e))?;
    validate_subd_params(
        kind,
        &cage.vertices,
        &cage.faces,
        args.subdiv_levels,
        &args.edge_creases,
        &args.vertex_creases,
    )?;
    Ok((
        args.name,
        SurfacingOperation::SubdSurface {
            vertices: cage.vertices,
            faces: cage.faces,
            subdiv_levels: args.subdiv_levels,
            edge_creases: args.edge_creases,
            vertex_creases: args.vertex_creases,
        },
    ))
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
    for crease in edge_creases {
        if !crease.sharpness.is_finite() || !(0.0..=1.0).contains(&crease.sharpness) {
            return Err(wire_err(
                format!("{kind}.edgeCreases"),
                format!("sharpness in [0.0, 1.0], got {}", crease.sharpness),
            ));
        }
    }
    for (&v, &sharpness) in vertex_creases {
        if v >= vertices.len() || !sharpness.is_finite() || !(0.0..=1.0).contains(&sharpness) {
            return Err(wire_err(
                format!("{kind}.vertexCreases"),
                format!("valid vertex index with sharpness in [0.0, 1.0], got {v}:{sharpness}"),
            ));
        }
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubdSurfaceWireArgs {
    vertices: Vec<[f64; 3]>,
    faces: Vec<Vec<usize>>,
    #[serde(default = "default_subdiv_levels")]
    subdiv_levels: usize,
    #[serde(default)]
    edge_creases: Vec<SubdEdgeCrease>,
    #[serde(default)]
    vertex_creases: BTreeMap<usize, f64>,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConvertFreeformWireArgs {
    #[serde(default)]
    freeform_feature: Option<String>,
    #[serde(default)]
    source_feature: Option<String>,
    #[serde(default)]
    feature: Option<String>,
    #[serde(default)]
    vertices: Vec<[f64; 3]>,
    #[serde(default)]
    faces: Vec<Vec<usize>>,
    #[serde(default = "default_subdiv_levels")]
    subdiv_levels: usize,
    #[serde(default)]
    edge_creases: Vec<SubdEdgeCrease>,
    #[serde(default)]
    vertex_creases: BTreeMap<usize, f64>,
    #[serde(default)]
    name: Option<String>,
}
