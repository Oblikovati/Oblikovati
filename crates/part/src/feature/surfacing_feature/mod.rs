// SPDX-License-Identifier: GPL-2.0-only
//! First-class Part `SurfacingFeature` definition, strict `.opd` recipe, and evaluation inputs
//! (Milestone M49 Steps 2, 6B-1, 7B; #4251, #4252, #4253, #4254, #4257, #4261).

pub mod analytic_promote;
pub mod cv_sculpt;
mod eval;
mod eval_ext;
mod eval_helpers;
mod eval_mesh;
mod eval_ops;
mod eval_ops_prim;
mod eval_primitives;
mod eval_square;
mod freeform_promote;
pub mod inputs;
mod inputs_resolve;
pub mod kinds;
mod resolve;
mod resolve_curves;
mod resolve_mesh_subd;
mod resolve_params;
mod sketch_curves;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_ext;
#[cfg(test)]
mod tests_mesh_square;
#[cfg(test)]
mod tests_s1_s28;

pub use cv_sculpt::{CvSculptOffset, local_cv_uvn_frame};
pub use freeform_promote::freeform_to_subd_cage;
pub use inputs::{
    ParameterId, SurfacingGeometryRef, SurfacingInputRefs, resolve_curve_ref,
    resolve_surface_body_ref, resolve_surface_ref, resolve_work_plane_ref,
};
pub use kinds::{
    CurveEditRecipe, MeshFeatureOptions, SurfacingCurveKind, SurfacingDeformKind, SurfacingMeshKind,
};
pub use resolve::apply_parameter_expressions;
pub(crate) use resolve_mesh_subd::patch_to_triangle_mesh;

use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::align_rebuild::AlignSurfaceOptions;
use crate::surfacing::fillets_blends::{FlangeSpec, FreeformBlendSpec, SurfaceFilletSpec};
use crate::surfacing::mesh::TriangleMesh;
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, SkinOptions};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::trim_extend::{ExtendMode, TrimKeepRegion};
use crate::surfacing::{ContinuityOrder, NurbsCurve3D};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use kinds::{
    default_edge_influence, default_fair_iterations, default_lock_boundary, default_planarity_tol,
    default_subd_levels, default_true, is_default_edge_influence, is_true, is_zero_f64, is_zero_u8,
};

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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        options: Option<SkinOptions>,
    },
    Rail {
        profile: NurbsCurve3D,
        rail_1: NurbsCurve3D,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rail_2: Option<NurbsCurve3D>,
        #[serde(default, skip_serializing_if = "is_zero_f64")]
        crown: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        continuity: Option<ContinuityOrder>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        parallel: bool,
    },
    Square {
        c0: NurbsCurve3D,
        c1: NurbsCurve3D,
        d0: NurbsCurve3D,
        d1: NurbsCurve3D,
        #[serde(default, skip_serializing_if = "is_zero_f64")]
        crown: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        boundary_continuity: Option<ContinuityOrder>,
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        degree: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spans: Option<usize>,
    },
    PrimitiveCylinder {
        origin: [f64; 3],
        axis: [f64; 3],
        radius: f64,
        height: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        degree: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spans: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sweep: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caps: Option<u8>,
    },
    PrimitiveSphere {
        center: [f64; 3],
        radius: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        degree: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spans: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sweep: Option<f64>,
    },
    PrimitiveCone {
        origin: [f64; 3],
        axis: [f64; 3],
        bottom_radius: f64,
        top_radius: f64,
        height: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        degree: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spans: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sweep: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caps: Option<u8>,
    },
    PrimitiveTorus {
        center: [f64; 3],
        axis: [f64; 3],
        major_radius: f64,
        minor_radius: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        degree: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spans: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sweep: Option<f64>,
    },
    PrimitiveCube {
        origin: [f64; 3],
        size_x: f64,
        size_y: f64,
        size_z: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        degree: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spans: Option<usize>,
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        base_body: Option<Box<BrepBodyModel>>,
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
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        merge: bool,
    },
    AlignSurface {
        master_surface: NurbsSurfacePatch,
        master_edge: SurfaceBoundaryEdge,
        slave_surface: NurbsSurfacePatch,
        slave_edge: SurfaceBoundaryEdge,
        continuity: ContinuityOrder,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        gap: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        options: Option<AlignSurfaceOptions>,
    },
    RebuildSurface {
        base_surface: NurbsSurfacePatch,
        u_degree: usize,
        v_degree: usize,
        u_spans: usize,
        v_spans: usize,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        non_rational: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_deviation: Option<f64>,
    },
    FairSurface {
        base_surface: NurbsSurfacePatch,
        smoothing_factor: f64,
        #[serde(default = "default_fair_iterations")]
        iterations: usize,
        #[serde(default = "default_lock_boundary")]
        lock_boundary: bool,
        #[serde(default = "default_true", skip_serializing_if = "is_true")]
        smooth_u: bool,
        #[serde(default = "default_true", skip_serializing_if = "is_true")]
        smooth_v: bool,
        #[serde(
            default = "default_edge_influence",
            skip_serializing_if = "is_default_edge_influence"
        )]
        edge_influence: f64,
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
    Curve3D {
        kind: SurfacingCurveKind,
        curve: NurbsCurve3D,
    },
    DeformSurface {
        kind: SurfacingDeformKind,
        base_surface: NurbsSurfacePatch,
        magnitude: f64,
        #[serde(default, skip_serializing_if = "is_zero_u8")]
        axis: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        axis_origin: Option<[f64; 3]>,
        #[serde(default, skip_serializing_if = "is_zero_f64")]
        range_min: f64,
        #[serde(
            default = "default_edge_influence",
            skip_serializing_if = "is_default_edge_influence"
        )]
        range_max: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lattice_counts: Option<[usize; 3]>,
    },
    MeshSurface {
        kind: SurfacingMeshKind,
        mesh: TriangleMesh,
        #[serde(default)]
        iterations: u32,
        #[serde(default)]
        factor: f64,
    },
    CvSculpt {
        base_surface: NurbsSurfacePatch,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        offsets: Vec<CvSculptOffset>,
    },
}

/// Strict versioned `.opd` persistence recipe for a first-class `Surfacing` part feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SurfacingFeatureRecipe {
    pub version: u32,
    pub operation: SurfacingOperation,
    #[serde(default, skip_serializing_if = "SurfacingInputRefs::is_empty")]
    pub input_refs: SurfacingInputRefs,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curve_edit_recipe: Option<CurveEditRecipe>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh_options: Option<MeshFeatureOptions>,
}

/// Validated owned definition of a first-class `Surfacing` feature in part history.
#[derive(Clone, Debug)]
pub struct SurfacingFeatureDefinition {
    recipe: std::sync::Arc<SurfacingFeatureRecipe>,
}

impl PartialEq for SurfacingFeatureDefinition {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.recipe, &other.recipe) || self.recipe == other.recipe
    }
}

/// Resolved surfacing inputs passed to the Martensite evaluator during deterministic part replay.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSurfacingFeature {
    pub operation: SurfacingOperation,
    pub mesh_options: Option<MeshFeatureOptions>,
}

impl SurfacingFeatureDefinition {
    /// Construct a validated surfacing feature definition (`version: 1`).
    pub fn new(operation: SurfacingOperation) -> Result<Self, String> {
        Self::new_with_refs(operation, SurfacingInputRefs::default())
    }

    /// Construct a validated surfacing feature definition with associative document geometry refs.
    pub fn new_with_refs(
        operation: SurfacingOperation,
        input_refs: SurfacingInputRefs,
    ) -> Result<Self, String> {
        Self::new_with_mesh_options(operation, input_refs, None)
    }

    /// Construct a validated surfacing feature definition with explicit mesh/fit options.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::legacy::feature::surfacing_feature::{
    ///     MeshFeatureOptions, SurfacingFeatureDefinition, SurfacingInputRefs, SurfacingOperation,
    /// };
    /// fn wrap(op: SurfacingOperation) -> Result<SurfacingFeatureDefinition, String> {
    ///     SurfacingFeatureDefinition::new_with_mesh_options(
    ///         op,
    ///         SurfacingInputRefs::default(),
    ///         Some(MeshFeatureOptions { solid: true, target_spans: None }),
    ///     )
    /// }
    /// ```
    pub fn new_with_mesh_options(
        operation: SurfacingOperation,
        input_refs: SurfacingInputRefs,
        mesh_options: Option<MeshFeatureOptions>,
    ) -> Result<Self, String> {
        operation
            .build_body_model_with_mesh_options(mesh_options)
            .map_err(|cause| format!("surfacing feature validation: {cause}"))?;
        let recipe = SurfacingFeatureRecipe {
            version: 1,
            operation,
            input_refs,
            curve_edit_recipe: None,
            mesh_options,
        };
        Ok(Self {
            recipe: std::sync::Arc::new(recipe),
        })
    }

    /// Return the persisted [`MeshFeatureOptions`] on this feature, if any.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::legacy::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn check(def: &SurfacingFeatureDefinition) { let _ = def.mesh_options(); }
    /// ```
    pub fn mesh_options(&self) -> Option<MeshFeatureOptions> {
        self.recipe.mesh_options
    }

    /// Attach an associative [`CurveEditRecipe`] so curve edits recompute from upstream parents.
    ///
    /// # Example
    /// ```ignore
    /// let def = def.with_curve_edit_recipe(CurveEditRecipe::Rebuild { degree: 3, spans: 4 });
    /// ```
    pub fn with_curve_edit_recipe(self, edit: CurveEditRecipe) -> Self {
        let mut recipe = (*self.recipe).clone();
        recipe.curve_edit_recipe = Some(edit);
        Self {
            recipe: std::sync::Arc::new(recipe),
        }
    }

    /// Return the associative [`CurveEditRecipe`] persisted on this feature, if any.
    ///
    /// # Example
    /// ```ignore
    /// let _recipe = def.curve_edit_recipe();
    /// ```
    pub fn curve_edit_recipe(&self) -> Option<&CurveEditRecipe> {
        self.recipe.curve_edit_recipe.as_ref()
    }

    /// Validate and restore a surfacing feature from a persisted `.opd` recipe.
    pub fn from_recipe(recipe: &SurfacingFeatureRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "surfacing feature recipe version {}: expected 1",
                recipe.version
            ));
        }
        recipe
            .operation
            .build_body_model_with_mesh_options(recipe.mesh_options)
            .map_err(|cause| format!("surfacing feature validation: {cause}"))?;
        Ok(Self {
            recipe: std::sync::Arc::new(recipe.clone()),
        })
    }

    /// Return the serializable `.opd` recipe.
    pub fn recipe(&self) -> SurfacingFeatureRecipe {
        (*self.recipe).clone()
    }

    /// Return the validated surfacing operation.
    pub fn operation(&self) -> &SurfacingOperation {
        &self.recipe.operation
    }

    /// Return any associative document geometry references recorded on this feature.
    pub fn input_refs(&self) -> &SurfacingInputRefs {
        &self.recipe.input_refs
    }

    /// Resolve this definition for deterministic kernel evaluation.
    pub fn resolve(&self) -> ResolvedSurfacingFeature {
        ResolvedSurfacingFeature {
            operation: self.recipe.operation.clone(),
            mesh_options: self.recipe.mesh_options,
        }
    }
}
