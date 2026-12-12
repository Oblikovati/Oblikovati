// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F11 hybrid triangle mesh processing, scan repair, and Mesh-to-NURBS
//! surface fitting (#4258).

use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingMeshKind, SurfacingOperation},
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing::finalize_surfacing_feature,
        wire_surfacing_refs::{opt_name, opt_serde},
    },
    surfacing::mesh::TriangleMesh,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Parse `features.add` for F11 mesh surfacing kinds (`meshSurface`, `nurbsToMesh`,
/// `meshSmooth`, `meshReduce`, `meshHoleFill`, `meshOffset`, `fitNurbsFromMesh`).
pub(crate) fn wire_add_surfacing_mesh(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let mode = p
        .get("mode")
        .or_else(|| p.get("operation"))
        .and_then(Value::as_str);
    let mesh_kind = resolve_mesh_kind(kind, mode)?;
    let mesh = resolve_mesh(p)?;
    let iterations = opt_serde::<u32>(p, "iterations").unwrap_or(0);
    let factor = opt_serde::<f64>(p, "factor").unwrap_or(0.0);
    validate_mesh_args(kind, mesh_kind, &mesh, iterations, factor)?;
    let op = SurfacingOperation::MeshSurface {
        kind: mesh_kind,
        mesh,
        iterations,
        factor,
    };
    finalize_surfacing_feature(doc, kind, opt_name(p), op)
}

fn resolve_mesh_kind(kind: &str, mode: Option<&str>) -> Result<SurfacingMeshKind, DomainError> {
    let raw = match kind {
        "meshSurface" => mode.map(str::trim).unwrap_or("fitNurbsFromMesh"),
        other => other,
    };
    match raw {
        "nurbsToMesh" => Ok(SurfacingMeshKind::NurbsToMesh),
        "meshSmooth" | "smooth" => Ok(SurfacingMeshKind::MeshSmooth),
        "meshReduce" | "reduce" => Ok(SurfacingMeshKind::MeshReduce),
        "meshHoleFill" | "holeFill" => Ok(SurfacingMeshKind::MeshHoleFill),
        "meshOffset" | "offset" => Ok(SurfacingMeshKind::MeshOffset),
        "fitNurbsFromMesh" | "fitNurbs" => Ok(SurfacingMeshKind::FitNurbsFromMesh),
        other => Err(wire_err(
            "meshSurface mode",
            format!(
                "nurbsToMesh|meshSmooth|meshReduce|meshHoleFill|meshOffset|fitNurbsFromMesh, got {other:?}"
            ),
        )),
    }
}

fn resolve_mesh(p: &Value) -> Result<TriangleMesh, DomainError> {
    if let Some(mesh) = opt_serde::<TriangleMesh>(p, "mesh") {
        return Ok(mesh);
    }
    let vertices = opt_serde::<Vec<[f64; 3]>>(p, "vertices")
        .ok_or_else(|| wire_err("meshSurface", "mesh or vertices+triangles"))?;
    let triangles = opt_serde::<Vec<[usize; 3]>>(p, "triangles")
        .ok_or_else(|| wire_err("meshSurface", "triangles array"))?;
    Ok(TriangleMesh {
        vertices,
        triangles,
    })
}

fn validate_mesh_args(
    kind: &str,
    mesh_kind: SurfacingMeshKind,
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
) -> Result<(), DomainError> {
    mesh.validate().map_err(|e| wire_err(kind, e))?;
    if !factor.is_finite() {
        return Err(wire_err(format!("{kind}.factor"), "finite number"));
    }
    if iterations > 200 {
        return Err(wire_err(
            format!("{kind}.iterations"),
            format!("0..=200, got {iterations}"),
        ));
    }
    if matches!(mesh_kind, SurfacingMeshKind::MeshSmooth) && !(0.0..1.0).contains(&factor) {
        return Err(wire_err(
            format!("{kind}.factor"),
            format!("smoothing weight in [0.0, 1.0), got {factor}"),
        ));
    }
    Ok(())
}
