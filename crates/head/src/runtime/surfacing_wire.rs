// SPDX-License-Identifier: GPL-2.0-only
//! Runtime wire dispatch for F11 mesh surfacing (`meshSurface` and shorthands)
//! and F12 deformation surfacing (`deformSurface` and shorthands) on the live desktop window.

use super::wire_server::{WireRequest, WireResponse};
use crate::scripts::ScriptDocumentOwner;
use oblikovati_api::wire::{AddFeatureArgs, FeatureInfo, METHOD_FEATURES_ADD};
use oblikovati_model::{
    feature::surfacing_feature::{
        SurfacingDeformKind, SurfacingFeatureDefinition, SurfacingMeshKind, SurfacingOperation,
    },
    surfacing::{mesh::TriangleMesh, primary_surfaces::NurbsSurfacePatch},
};
use serde::Deserialize;
use serde_json::Value;

/// Intercept `features.add` for F11/F12 surfacing kinds not present in frozen `crates/automation`.
pub(super) fn try_dispatch_runtime_surfacing<D: ScriptDocumentOwner>(
    req: &WireRequest,
    payload: &[u8],
    owner: &mut D,
) -> Option<WireResponse> {
    if req.method != METHOD_FEATURES_ADD {
        return None;
    }
    let args: AddFeatureArgs = serde_json::from_slice(payload).ok()?;
    let p = args.args.0.as_ref().unwrap_or(&Value::Null);
    let parsed = parse_mesh_feature(args.kind.as_str(), p)
        .or_else(|| parse_deform_feature(args.kind.as_str(), p))?;
    match parsed.and_then(|(name, def)| commit_surfacing(owner, name, def)) {
        Ok(Some(info)) => encode_feature_info(req.id, info),
        Ok(None) => None,
        Err(err) => Some(WireResponse::err(req.id, err)),
    }
}

fn commit_surfacing<D: ScriptDocumentOwner>(
    owner: &mut D,
    name: Option<String>,
    def: SurfacingFeatureDefinition,
) -> Result<Option<FeatureInfo>, String> {
    let Some((id, final_name, kind)) = owner.add_surfacing_operation(name, def)? else {
        return Ok(None);
    };
    Ok(Some(FeatureInfo {
        id,
        name: final_name,
        kind,
        suppressed: false,
        health: String::new(),
    }))
}

fn encode_feature_info(id: u64, info: FeatureInfo) -> Option<WireResponse> {
    Some(match serde_json::to_value(info) {
        Ok(val) => WireResponse::ok(id, val),
        Err(err) => WireResponse::err(id, format!("wire encode features.add: {err}")),
    })
}

fn parse_mesh_feature(
    kind: &str,
    p: &Value,
) -> Option<Result<(Option<String>, SurfacingFeatureDefinition), String>> {
    if !matches!(
        kind,
        "meshSurface"
            | "nurbsToMesh"
            | "meshSmooth"
            | "meshReduce"
            | "meshHoleFill"
            | "meshOffset"
            | "fitNurbsFromMesh"
    ) {
        return None;
    }
    Some(build_mesh_definition(kind, p))
}

fn build_mesh_definition(
    kind: &str,
    p: &Value,
) -> Result<(Option<String>, SurfacingFeatureDefinition), String> {
    let args: MeshArgs =
        serde_json::from_value(p.clone()).map_err(|e| format!("{kind}: invalid args: {e}"))?;
    let raw = if kind == "meshSurface" {
        args.mode
            .as_deref()
            .map(str::trim)
            .unwrap_or("fitNurbsFromMesh")
    } else {
        kind
    };
    let mesh_kind = match raw {
        "nurbsToMesh" => SurfacingMeshKind::NurbsToMesh,
        "meshSmooth" | "smooth" => SurfacingMeshKind::MeshSmooth,
        "meshReduce" | "reduce" => SurfacingMeshKind::MeshReduce,
        "meshHoleFill" | "holeFill" => SurfacingMeshKind::MeshHoleFill,
        "meshOffset" | "offset" => SurfacingMeshKind::MeshOffset,
        "fitNurbsFromMesh" | "fitNurbs" => SurfacingMeshKind::FitNurbsFromMesh,
        other => return Err(format!("{kind}: unsupported mesh mode {other:?}")),
    };
    let mesh = match args.mesh {
        Some(m) => m,
        None => TriangleMesh {
            vertices: args
                .vertices
                .ok_or_else(|| format!("{kind}: expected mesh or vertices+triangles"))?,
            triangles: args
                .triangles
                .ok_or_else(|| format!("{kind}: expected triangles array"))?,
        },
    };
    mesh.validate().map_err(|e| format!("{kind}: {e}"))?;
    if !args.factor.is_finite() || args.iterations > 200 {
        return Err(format!("{kind}: invalid factor/iterations"));
    }
    let op = SurfacingOperation::MeshSurface {
        kind: mesh_kind,
        mesh,
        iterations: args.iterations,
        factor: args.factor,
    };
    let def = SurfacingFeatureDefinition::new(op).map_err(|e| format!("{kind}: {e}"))?;
    Ok((args.name, def))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MeshArgs {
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

fn default_range_max() -> f64 {
    1.0
}

fn parse_deform_feature(
    kind: &str,
    p: &Value,
) -> Option<Result<(Option<String>, SurfacingFeatureDefinition), String>> {
    if !matches!(
        kind,
        "deformSurface"
            | "latticeFfd"
            | "bendDeform"
            | "twistDeform"
            | "taperDeform"
            | "stretchDeform"
    ) {
        return None;
    }
    Some(build_deform_definition(kind, p))
}

fn build_deform_definition(
    kind: &str,
    p: &Value,
) -> Result<(Option<String>, SurfacingFeatureDefinition), String> {
    let args: DeformArgs =
        serde_json::from_value(p.clone()).map_err(|e| format!("{kind}: invalid args: {e}"))?;
    let raw = if kind == "deformSurface" {
        args.mode.as_deref().map(str::trim).unwrap_or("bend")
    } else {
        kind
    };
    let deform_kind = match raw {
        "latticeFfd" | "lattice" | "ffd" => SurfacingDeformKind::LatticeFfd,
        "bendDeform" | "bend" => SurfacingDeformKind::Bend,
        "twistDeform" | "twist" => SurfacingDeformKind::Twist,
        "taperDeform" | "taper" => SurfacingDeformKind::Taper,
        "stretchDeform" | "stretch" => SurfacingDeformKind::Stretch,
        other => return Err(format!("{kind}: unsupported deform mode {other:?}")),
    };
    if !args.magnitude.is_finite() || args.axis > 2 || args.range_min >= args.range_max {
        return Err(format!("{kind}: invalid magnitude, axis, or range"));
    }
    let op = SurfacingOperation::DeformSurface {
        kind: deform_kind,
        base_surface: args.base_surface,
        magnitude: args.magnitude,
        axis: args.axis,
        range_min: args.range_min,
        range_max: args.range_max,
        lattice_counts: args.lattice_counts,
    };
    let def = SurfacingFeatureDefinition::new(op).map_err(|e| format!("{kind}: {e}"))?;
    Ok((args.name, def))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeformArgs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default, alias = "operation")]
    mode: Option<String>,
    base_surface: NurbsSurfacePatch,
    magnitude: f64,
    #[serde(default)]
    axis: u8,
    #[serde(default)]
    range_min: f64,
    #[serde(default = "default_range_max")]
    range_max: f64,
    #[serde(default)]
    lattice_counts: Option<[usize; 3]>,
}
