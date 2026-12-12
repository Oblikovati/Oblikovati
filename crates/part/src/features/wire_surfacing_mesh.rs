// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F11 hybrid triangle mesh processing, scan repair, and Mesh-to-NURBS
//! surface fitting (#4258, #4261).
//! When a canonical `(FeatureId, ReferenceKey)` / `SurfacingEntityRef` target is supplied,
//! handlers record `reads()` provenance and supersede the consumed target body in place.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfacingGeometryRef, SurfacingMeshKind, SurfacingOperation, patch_to_triangle_mesh,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            finalize_with_refs, has_target_surface_ref, opt_name, opt_serde,
            resolve_target_surface, single_body_refs,
        },
    },
    surfacing::mesh::TriangleMesh,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Parse `features.add` for F11 mesh surfacing kinds (`meshSurface`, `nurbsToMesh`,
/// `meshSmooth`, `meshReduce`, `meshHoleFill`, `meshOffset`, `fitNurbsFromMesh`).
pub(crate) fn wire_add_surfacing_mesh(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let mode = p
        .get("mode")
        .or_else(|| p.get("operation"))
        .and_then(Value::as_str);
    let mesh_kind = resolve_mesh_kind(kind, mode)?;
    let (mesh, geom_ref) = resolve_mesh_input(doc, eval, p, kind)?;
    let iterations = opt_serde::<u32>(p, "iterations").unwrap_or(0);
    let factor = opt_serde::<f64>(p, "factor").unwrap_or(0.0);
    validate_mesh_args(kind, mesh_kind, &mesh, iterations, factor)?;
    let op = SurfacingOperation::MeshSurface {
        kind: mesh_kind,
        mesh,
        iterations,
        factor,
    };
    finalize_with_refs(doc, kind, opt_name(p), op, single_body_refs(geom_ref))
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

fn resolve_mesh_input(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
    kind: &str,
) -> Result<(TriangleMesh, Option<SurfacingGeometryRef>), DomainError> {
    if has_target_surface_ref(p) {
        let resolved = resolve_target_surface(doc, eval, p, kind)?;
        let mesh = extract_target_mesh(doc, resolved.geom_ref.as_ref())
            .unwrap_or_else(|| patch_to_triangle_mesh(&resolved.patch, 8, 8));
        return Ok((mesh, resolved.geom_ref));
    }
    Ok((resolve_standalone_mesh(p)?, None))
}

fn extract_target_mesh(
    doc: &PartDocument,
    geom_ref: Option<&SurfacingGeometryRef>,
) -> Option<TriangleMesh> {
    let fid = geom_ref?.bound_feature_id()?;
    let rec = doc.features().get(fid).ok()?;
    let PartFeatureDefinition::Surfacing(def) = rec.definition() else {
        return None;
    };
    let snap = doc.to_eval_snapshot();
    let op = def
        .resolve_with_snapshot(&snap, Some(fid))
        .unwrap_or_else(|_| def.operation().clone());
    match op {
        SurfacingOperation::MeshSurface { mesh, .. } => Some(mesh),
        _ => None,
    }
}

fn resolve_standalone_mesh(p: &Value) -> Result<TriangleMesh, DomainError> {
    if let Some(mesh) = opt_serde::<TriangleMesh>(p, "mesh") {
        return Ok(mesh);
    }
    let vertices = opt_serde::<Vec<[f64; 3]>>(p, "vertices")
        .ok_or_else(|| wire_err("meshSurface", "targetRef, mesh, or vertices+triangles"))?;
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
    validate_mesh_bounds(kind, mesh_kind, iterations, factor)
}

fn validate_mesh_bounds(
    kind: &str,
    mesh_kind: SurfacingMeshKind,
    iterations: u32,
    factor: f64,
) -> Result<(), DomainError> {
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
