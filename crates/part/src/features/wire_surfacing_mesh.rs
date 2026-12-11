// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F11 hybrid triangle mesh processing, scan repair, and Mesh-to-NURBS
//! surface fitting (#4258).

use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingMeshKind, SurfacingOperation},
    },
    features::{wire_helpers::wire_err, wire_surfacing::finalize_surfacing_feature},
    surfacing::mesh::TriangleMesh,
};
use oblikovati_foundation::DomainError;
use serde::Deserialize;
use serde_json::Value;

/// Parse `features.add` for F11 mesh surfacing kinds (`meshSurface`, `nurbsToMesh`,
/// `meshSmooth`, `meshReduce`, `meshHoleFill`, `meshOffset`, `fitNurbsFromMesh`).
pub(crate) fn wire_add_surfacing_mesh(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: MeshSurfaceWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(kind, e))?;
    let mesh_kind = resolve_mesh_kind(kind, args.mode.as_deref())?;
    let mesh = resolve_mesh(&args)?;
    validate_mesh_args(kind, mesh_kind, &mesh, args.iterations, args.factor)?;
    let op = SurfacingOperation::MeshSurface {
        kind: mesh_kind,
        mesh,
        iterations: args.iterations,
        factor: args.factor,
    };
    finalize_surfacing_feature(doc, kind, args.name, op)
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

fn resolve_mesh(args: &MeshSurfaceWireArgs) -> Result<TriangleMesh, DomainError> {
    if let Some(mesh) = &args.mesh {
        return Ok(mesh.clone());
    }
    let vertices = args
        .vertices
        .clone()
        .ok_or_else(|| wire_err("meshSurface", "mesh or vertices+triangles"))?;
    let triangles = args
        .triangles
        .clone()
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MeshSurfaceWireArgs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default, alias = "operation")]
    mode: Option<String>,
    #[serde(default)]
    mesh: Option<TriangleMesh>,
    #[serde(default)]
    vertices: Option<Vec<[f64; 3]>>,
    #[serde(default)]
    triangles: Option<Vec<[usize; 3]>>,
    #[serde(default)]
    iterations: u32,
    #[serde(default)]
    factor: f64,
}
