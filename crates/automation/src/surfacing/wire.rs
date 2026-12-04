// SPDX-License-Identifier: GPL-2.0-only
//! Wire argument structs for first-class M49 `Surfacing` automation & Lua `features.add` calls.

use oblikovati_model::{
    feature::{
        non_parametric_base::BrepBodyModel,
        surfacing_feature::{SubdEdgeCrease, SurfaceTrimTool},
    },
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        fillets_blends::{FlangeSpec, FreeformBlendSpec, SurfaceFilletSpec},
        primary_surfaces::NurbsSurfacePatch,
        symmetry::SurfaceBoundaryEdge,
        trim_extend::{ExtendMode, TrimKeepRegion},
    },
};
use serde::Deserialize;
use std::collections::BTreeMap;

fn default_planarity_tol() -> f64 {
    1e-4
}

fn default_fair_iterations() -> usize {
    10
}

fn default_lock_boundary() -> bool {
    true
}

fn default_subd_levels() -> usize {
    2
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSkinArgs {
    pub sections: Vec<NurbsCurve3D>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireRailArgs {
    pub profile: NurbsCurve3D,
    pub rail_1: NurbsCurve3D,
    #[serde(default)]
    pub rail_2: Option<NurbsCurve3D>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSquareArgs {
    pub c0: NurbsCurve3D,
    pub c1: NurbsCurve3D,
    pub d0: NurbsCurve3D,
    pub d1: NurbsCurve3D,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSurfaceRevolveArgs {
    pub profile: NurbsCurve3D,
    pub axis_origin: [f64; 3],
    pub axis_dir: [f64; 3],
    pub angle_rad: f64,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSurfacePrimitiveArgs {
    pub primitive: String,
    #[serde(default)]
    pub origin: Option<[f64; 3]>,
    #[serde(default)]
    pub center: Option<[f64; 3]>,
    #[serde(default)]
    pub u_axis: Option<[f64; 3]>,
    #[serde(default)]
    pub v_axis: Option<[f64; 3]>,
    #[serde(default)]
    pub axis: Option<[f64; 3]>,
    #[serde(default)]
    pub width: Option<f64>,
    #[serde(default)]
    pub height: Option<f64>,
    #[serde(default)]
    pub radius: Option<f64>,
    #[serde(default)]
    pub bottom_radius: Option<f64>,
    #[serde(default)]
    pub top_radius: Option<f64>,
    #[serde(default)]
    pub major_radius: Option<f64>,
    #[serde(default)]
    pub minor_radius: Option<f64>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSetPlanarArgs {
    pub boundary: NurbsCurve3D,
    #[serde(default = "default_planarity_tol")]
    pub planarity_tol: f64,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSurfaceOffsetArgs {
    pub base_surface: NurbsSurfacePatch,
    pub distance: f64,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireFreeformBlendArgs {
    pub spec: FreeformBlendSpec,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireFlangeArgs {
    pub spec: FlangeSpec,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSurfaceFilletArgs {
    pub spec: SurfaceFilletSpec,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireTrimSurfaceArgs {
    pub base_surface: NurbsSurfacePatch,
    pub tool: SurfaceTrimTool,
    pub keep: TrimKeepRegion,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireUntrimSurfaceArgs {
    pub body: BrepBodyModel,
    #[serde(default)]
    pub face_index: usize,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireExtendSurfaceArgs {
    pub base_surface: NurbsSurfacePatch,
    pub edge: SurfaceBoundaryEdge,
    #[serde(default)]
    pub distance: Option<f64>,
    #[serde(default)]
    pub percent: Option<f64>,
    pub mode: ExtendMode,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireAlignSurfaceArgs {
    pub master_surface: NurbsSurfacePatch,
    pub master_edge: SurfaceBoundaryEdge,
    pub slave_surface: NurbsSurfacePatch,
    pub slave_edge: SurfaceBoundaryEdge,
    pub continuity: ContinuityOrder,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireRebuildSurfaceArgs {
    pub base_surface: NurbsSurfacePatch,
    pub u_degree: usize,
    pub v_degree: usize,
    pub u_spans: usize,
    pub v_spans: usize,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireFairSurfaceArgs {
    pub base_surface: NurbsSurfacePatch,
    pub smoothing_factor: f64,
    #[serde(default = "default_fair_iterations")]
    pub iterations: usize,
    #[serde(default = "default_lock_boundary")]
    pub lock_boundary: bool,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSubdSurfaceArgs {
    pub vertices: Vec<[f64; 3]>,
    pub faces: Vec<Vec<usize>>,
    #[serde(default = "default_subd_levels")]
    pub subdiv_levels: usize,
    #[serde(default)]
    pub edge_creases: Vec<SubdEdgeCrease>,
    #[serde(default)]
    pub vertex_creases: BTreeMap<usize, f64>,
    #[serde(default)]
    pub name: Option<String>,
}
