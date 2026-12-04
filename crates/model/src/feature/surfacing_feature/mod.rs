// SPDX-License-Identifier: GPL-2.0-only
//! First-class Part `SurfacingFeature` definition, strict `.opd` recipe, and evaluation inputs
//! (Milestone M49 Steps 2, 6B-1, 7B; #4251, #4252, #4253, #4254, #4257, #4261).

mod eval;
#[cfg(test)]
mod tests;

use crate::feature::{FeatureReadFootprint, non_parametric_base::BrepBodyModel};
use crate::surfacing::fillets_blends::{FlangeSpec, FreeformBlendSpec, SurfaceFilletSpec};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::trim_extend::{ExtendMode, TrimKeepRegion};
use crate::surfacing::{ContinuityOrder, NurbsCurve3D};
use serde::{Deserialize, Serialize};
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

/// Trimming boundary tool for a first-class `TrimSurface` feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "params",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum SurfaceTrimTool {
    /// Trim by a closed 2D UV polygon loop in the surface's natural domain.
    UvLoop { uv_loop: Vec<[f64; 2]> },
    /// Trim by projecting a 3D NURBS curve onto the surface (along `direction` or closest-point).
    Curve3D {
        curve: NurbsCurve3D,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<[f64; 3]>,
    },
    /// Trim by intersecting the surface with an analytic plane `(origin, normal)`.
    Plane { origin: [f64; 3], normal: [f64; 3] },
}

/// JSON-safe undirected edge crease entry for a first-class `SubdSurface` recipe.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubdEdgeCrease {
    pub v0: usize,
    pub v1: usize,
    pub sharpness: f64,
}

/// First-class Class-A surfacing operation stored in a `SurfacingFeatureDefinition`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "op",
    content = "params",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum SurfacingOperation {
    Skin {
        sections: Vec<NurbsCurve3D>,
    },
    Rail {
        profile: NurbsCurve3D,
        rail_1: NurbsCurve3D,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rail_2: Option<NurbsCurve3D>,
    },
    Square {
        c0: NurbsCurve3D,
        c1: NurbsCurve3D,
        d0: NurbsCurve3D,
        d1: NurbsCurve3D,
    },
    Revolve {
        profile: NurbsCurve3D,
        axis_origin: [f64; 3],
        axis_dir: [f64; 3],
        angle_rad: f64,
    },
    PrimitivePlane {
        origin: [f64; 3],
        u_axis: [f64; 3],
        v_axis: [f64; 3],
        width: f64,
        height: f64,
    },
    PrimitiveCylinder {
        origin: [f64; 3],
        axis: [f64; 3],
        radius: f64,
        height: f64,
    },
    PrimitiveSphere {
        center: [f64; 3],
        radius: f64,
    },
    PrimitiveCone {
        origin: [f64; 3],
        axis: [f64; 3],
        bottom_radius: f64,
        top_radius: f64,
        height: f64,
    },
    PrimitiveTorus {
        center: [f64; 3],
        axis: [f64; 3],
        major_radius: f64,
        minor_radius: f64,
    },
    PrimitiveCube {
        origin: [f64; 3],
        size_x: f64,
        size_y: f64,
        size_z: f64,
    },
    SetPlanar {
        boundary: NurbsCurve3D,
        #[serde(default = "default_planarity_tol")]
        planarity_tol: f64,
    },
    SurfaceOffset {
        base_surface: NurbsSurfacePatch,
        distance: f64,
    },
    FreeformBlend {
        spec: Box<FreeformBlendSpec>,
    },
    Flange {
        spec: Box<FlangeSpec>,
    },
    SurfaceFillet {
        spec: Box<SurfaceFilletSpec>,
    },
    TrimSurface {
        base_surface: NurbsSurfacePatch,
        tool: SurfaceTrimTool,
        keep: TrimKeepRegion,
    },
    UntrimSurface {
        body: Box<BrepBodyModel>,
        #[serde(default)]
        face_index: usize,
    },
    ExtendSurface {
        base_surface: NurbsSurfacePatch,
        edge: SurfaceBoundaryEdge,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        distance: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        percent: Option<f64>,
        mode: ExtendMode,
    },
    AlignSurface {
        master_surface: NurbsSurfacePatch,
        master_edge: SurfaceBoundaryEdge,
        slave_surface: NurbsSurfacePatch,
        slave_edge: SurfaceBoundaryEdge,
        continuity: ContinuityOrder,
    },
    RebuildSurface {
        base_surface: NurbsSurfacePatch,
        u_degree: usize,
        v_degree: usize,
        u_spans: usize,
        v_spans: usize,
    },
    FairSurface {
        base_surface: NurbsSurfacePatch,
        smoothing_factor: f64,
        #[serde(default = "default_fair_iterations")]
        iterations: usize,
        #[serde(default = "default_lock_boundary")]
        lock_boundary: bool,
    },
    SubdSurface {
        vertices: Vec<[f64; 3]>,
        faces: Vec<Vec<usize>>,
        #[serde(default = "default_subd_levels")]
        subdiv_levels: usize,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        edge_creases: Vec<SubdEdgeCrease>,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        vertex_creases: BTreeMap<usize, f64>,
    },
}

impl SurfacingOperation {
    /// Default Model Browser feature name prefix (e.g. `Skin1`, `SurfaceFillet1`, `SubdSurface1`).
    pub fn default_feature_prefix(&self) -> &'static str {
        match self {
            Self::Skin { .. } => "Skin",
            Self::Rail { .. } => "Rail",
            Self::Square { .. } => "Square",
            Self::Revolve { .. } => "Revolve",
            Self::PrimitivePlane { .. }
            | Self::PrimitiveCylinder { .. }
            | Self::PrimitiveSphere { .. }
            | Self::PrimitiveCone { .. }
            | Self::PrimitiveTorus { .. }
            | Self::PrimitiveCube { .. } => "SurfacePrimitive",
            Self::SetPlanar { .. } => "SetPlanar",
            Self::SurfaceOffset { .. } => "SurfaceOffset",
            Self::FreeformBlend { .. } => "FreeformBlend",
            Self::Flange { .. } => "Flange",
            Self::SurfaceFillet { .. } => "SurfaceFillet",
            Self::TrimSurface { .. } => "TrimSurface",
            Self::UntrimSurface { .. } => "UntrimSurface",
            Self::ExtendSurface { .. } => "ExtendSurface",
            Self::AlignSurface { .. } => "AlignSurface",
            Self::RebuildSurface { .. } => "RebuildSurface",
            Self::FairSurface { .. } => "FairSurface",
            Self::SubdSurface { .. } => "SubdSurface",
        }
    }

    /// Model Browser display kind label for this surfacing operation.
    pub fn browser_kind_name(&self) -> &'static str {
        match self {
            Self::Skin { .. } => "Skin",
            Self::Rail { .. } => "Rail",
            Self::Square { .. } => "Square",
            Self::Revolve { .. } => "Surface Revolve",
            Self::PrimitivePlane { .. }
            | Self::PrimitiveCylinder { .. }
            | Self::PrimitiveSphere { .. }
            | Self::PrimitiveCone { .. }
            | Self::PrimitiveTorus { .. }
            | Self::PrimitiveCube { .. } => "Surface Primitive",
            Self::SetPlanar { .. } => "Set Planar",
            Self::SurfaceOffset { .. } => "Surface Offset",
            Self::FreeformBlend { .. } => "Freeform Blend",
            Self::Flange { .. } => "Flange",
            Self::SurfaceFillet { .. } => "Surface Fillet",
            Self::TrimSurface { .. } => "Trim Surface",
            Self::UntrimSurface { .. } => "Untrim Surface",
            Self::ExtendSurface { .. } => "Extend Surface",
            Self::AlignSurface { .. } => "Align Surface",
            Self::RebuildSurface { .. } => "Rebuild Surface",
            Self::FairSurface { .. } => "Fair Surface",
            Self::SubdSurface { .. } => "SubD Surface",
        }
    }
}

/// Strict versioned `.opd` persistence recipe for a first-class `Surfacing` part feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SurfacingFeatureRecipe {
    pub version: u32,
    pub operation: SurfacingOperation,
}

/// Validated owned definition of a first-class `Surfacing` feature in part history.
#[derive(Clone, Debug, PartialEq)]
pub struct SurfacingFeatureDefinition {
    recipe: SurfacingFeatureRecipe,
}

/// Resolved surfacing inputs passed to the Martensite evaluator during deterministic part replay.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSurfacingFeature {
    pub operation: SurfacingOperation,
}

impl SurfacingFeatureDefinition {
    /// Construct a validated surfacing feature definition (`version: 1`).
    /// Example: `SurfacingFeatureDefinition::new(SurfacingOperation::PrimitiveSphere { center: [0.; 3], radius: 2.0 })?`.
    pub fn new(operation: SurfacingOperation) -> Result<Self, String> {
        let recipe = SurfacingFeatureRecipe {
            version: 1,
            operation,
        };
        Self::from_recipe(&recipe)
    }

    /// Validate and restore a surfacing feature from a persisted `.opd` recipe.
    /// Example: `SurfacingFeatureDefinition::from_recipe(&recipe)?`.
    pub fn from_recipe(recipe: &SurfacingFeatureRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "surfacing feature recipe version {}: expected 1",
                recipe.version
            ));
        }
        recipe
            .operation
            .build_body_model()
            .map_err(|cause| format!("surfacing feature validation: {cause}"))?;
        Ok(Self {
            recipe: recipe.clone(),
        })
    }

    /// Return the serializable `.opd` recipe.
    pub fn recipe(&self) -> SurfacingFeatureRecipe {
        self.recipe.clone()
    }

    /// Return the validated surfacing operation.
    pub fn operation(&self) -> &SurfacingOperation {
        &self.recipe.operation
    }

    /// Upstream dependency footprint read by this surfacing feature.
    pub fn reads(&self) -> FeatureReadFootprint {
        FeatureReadFootprint::default()
    }

    /// Resolve this definition for deterministic kernel evaluation.
    pub fn resolve(&self) -> ResolvedSurfacingFeature {
        ResolvedSurfacingFeature {
            operation: self.recipe.operation.clone(),
        }
    }
}
