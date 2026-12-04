// SPDX-License-Identifier: GPL-2.0-only
//! Wire argument structs for first-class M49 `Surfacing` automation & Lua `features.add` calls.

use super::wire_refs::{WireCurveRef, WireSurfaceRef};
use oblikovati_model::{
    feature::{
        non_parametric_base::BrepBodyModel,
        surfacing_feature::{SubdEdgeCrease, SurfaceTrimTool},
    },
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        fillets_blends::{
            FilletTrimType, FlangeSpec, FreeformBlendSpec, SurfaceFilletMode, SurfaceFilletSpec,
        },
        primary_surfaces::{NurbsSurfacePatch, SkinTopology},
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

fn default_smoothing_factor() -> f64 {
    0.5
}

fn default_extend_edge() -> SurfaceBoundaryEdge {
    SurfaceBoundaryEdge::UMin
}

fn default_extend_mode() -> ExtendMode {
    ExtendMode::Linear
}

fn default_true() -> bool {
    true
}

fn default_edge_influence() -> f64 {
    1.0
}

fn default_subd_levels() -> usize {
    2
}

/// Accepts either boolean (`true`/`false`) or integer cap count (`0`, `1`, `2`) in JSON/Lua.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum WirePrimitiveCaps {
    Bool(bool),
    Count(u8),
}

impl WirePrimitiveCaps {
    pub(super) fn into_count(self, default_for_true: u8) -> u8 {
        match self {
            Self::Bool(true) => default_for_true,
            Self::Bool(false) => 0,
            Self::Count(n) => n,
        }
    }
}

/// Accepts either boolean (`true` -> 4 spans, `false` -> off) or explicit span count in JSON/Lua.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum WireRebuildToggle {
    Bool(bool),
    Spans(usize),
}

impl WireRebuildToggle {
    pub(super) fn into_spans(self) -> Option<usize> {
        match self {
            Self::Bool(true) => Some(4),
            Self::Bool(false) => None,
            Self::Spans(n) => Some(n),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSkinArgs {
    #[serde(default)]
    pub sections: Vec<NurbsCurve3D>,
    #[serde(default)]
    pub sketch_curve_refs: Vec<WireCurveRef>,
    #[serde(default)]
    pub curve_refs: Vec<WireCurveRef>,
    #[serde(default)]
    pub crown: Option<f64>,
    #[serde(default)]
    pub crown_mode: Option<String>,
    #[serde(default)]
    pub topology: Option<SkinTopology>,
    #[serde(default)]
    pub rebuild: Option<WireRebuildToggle>,
    #[serde(default)]
    pub min_span_length: Option<f64>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireRailArgs {
    #[serde(default)]
    pub profile: Option<NurbsCurve3D>,
    #[serde(default)]
    pub rail_1: Option<NurbsCurve3D>,
    #[serde(default)]
    pub rail_2: Option<NurbsCurve3D>,
    #[serde(default)]
    pub sketch_curve_refs: Vec<WireCurveRef>,
    #[serde(default)]
    pub curve_refs: Vec<WireCurveRef>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSquareArgs {
    #[serde(default)]
    pub c0: Option<NurbsCurve3D>,
    #[serde(default)]
    pub c1: Option<NurbsCurve3D>,
    #[serde(default)]
    pub d0: Option<NurbsCurve3D>,
    #[serde(default)]
    pub d1: Option<NurbsCurve3D>,
    #[serde(default)]
    pub sketch_curve_refs: Vec<WireCurveRef>,
    #[serde(default)]
    pub curve_refs: Vec<WireCurveRef>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSurfaceRevolveArgs {
    #[serde(default)]
    pub profile: Option<NurbsCurve3D>,
    #[serde(default)]
    pub sketch_curve_refs: Vec<WireCurveRef>,
    #[serde(default)]
    pub curve_refs: Vec<WireCurveRef>,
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
    pub depth: Option<f64>,
    #[serde(default)]
    pub height: Option<f64>,
    #[serde(default)]
    pub size_x: Option<f64>,
    #[serde(default)]
    pub size_y: Option<f64>,
    #[serde(default)]
    pub size_z: Option<f64>,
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
    pub degree: Option<usize>,
    #[serde(default)]
    pub spans: Option<usize>,
    #[serde(default)]
    pub sweep: Option<f64>,
    #[serde(default)]
    pub caps: Option<WirePrimitiveCaps>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSetPlanarArgs {
    #[serde(default)]
    pub boundary: Option<NurbsCurve3D>,
    #[serde(default)]
    pub sketch_curve_refs: Vec<WireCurveRef>,
    #[serde(default)]
    pub curve_refs: Vec<WireCurveRef>,
    #[serde(default = "default_planarity_tol")]
    pub planarity_tol: f64,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireSurfaceOffsetArgs {
    #[serde(default)]
    pub base_surface: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub body_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub face_refs: Vec<WireSurfaceRef>,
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
    #[serde(default)]
    pub spec: Option<SurfaceFilletSpec>,
    #[serde(default)]
    pub body_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub face_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub mode: Option<SurfaceFilletMode>,
    #[serde(default)]
    pub radius: Option<f64>,
    #[serde(default)]
    pub form_factor: Option<f64>,
    #[serde(default)]
    pub continuity: Option<ContinuityOrder>,
    #[serde(default)]
    pub trim_type: Option<FilletTrimType>,
    #[serde(default)]
    pub flip_normal_a: Option<bool>,
    #[serde(default)]
    pub flip_normal_b: Option<bool>,
    #[serde(default)]
    pub u_samples: Option<usize>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireTrimSurfaceArgs {
    #[serde(default)]
    pub base_surface: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub body_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub face_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub sketch_curve_refs: Vec<WireCurveRef>,
    #[serde(default)]
    pub curve_refs: Vec<WireCurveRef>,
    #[serde(default)]
    pub tool: Option<SurfaceTrimTool>,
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
    #[serde(default)]
    pub base_surface: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub body_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub face_refs: Vec<WireSurfaceRef>,
    #[serde(default = "default_extend_edge")]
    pub edge: SurfaceBoundaryEdge,
    #[serde(default)]
    pub distance: Option<f64>,
    #[serde(default)]
    pub percent: Option<f64>,
    #[serde(default = "default_extend_mode")]
    pub mode: ExtendMode,
    #[serde(default)]
    pub merge: bool,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireAlignSurfaceArgs {
    #[serde(default)]
    pub master_surface: Option<NurbsSurfacePatch>,
    pub master_edge: SurfaceBoundaryEdge,
    #[serde(default)]
    pub slave_surface: Option<NurbsSurfacePatch>,
    pub slave_edge: SurfaceBoundaryEdge,
    #[serde(default)]
    pub body_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub face_refs: Vec<WireSurfaceRef>,
    pub continuity: ContinuityOrder,
    #[serde(default)]
    pub gap: Option<f64>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireRebuildSurfaceArgs {
    #[serde(default)]
    pub base_surface: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub body_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub face_refs: Vec<WireSurfaceRef>,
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
    #[serde(default)]
    pub base_surface: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub body_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub face_refs: Vec<WireSurfaceRef>,
    #[serde(default = "default_smoothing_factor")]
    pub smoothing_factor: f64,
    #[serde(default = "default_fair_iterations")]
    pub iterations: usize,
    #[serde(default = "default_true")]
    pub lock_boundary: bool,
    #[serde(default = "default_true")]
    pub smooth_u: bool,
    #[serde(default = "default_true")]
    pub smooth_v: bool,
    #[serde(default = "default_edge_influence")]
    pub edge_influence: f64,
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
