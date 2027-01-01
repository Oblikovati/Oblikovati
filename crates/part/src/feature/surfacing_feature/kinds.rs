// SPDX-License-Identifier: GPL-2.0-only
//! Typed operation kind enums for first-class `Curve3D`, `DeformSurface`, and `MeshSurface`
//! surfacing features (#4250, #4258, #4259, #4261).

use super::SurfacingGeometryRef;
use crate::surfacing::{
    ContinuityOrder, NurbsCurve3D, primary_surfaces::NurbsSurfacePatch,
    symmetry::SurfaceBoundaryEdge,
};
use serde::{Deserialize, Serialize};

fn default_one_f64() -> f64 {
    1.0
}

/// Target location along a parent curve for associative endpoint snapping (#4250).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CurveSnapAt {
    Start,
    End,
    Param(f64),
}

/// Associative snap configuration persisted on `CurveEditRecipe::Snapped` (#4250).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurveSnapRecipe {
    pub target_ref_index: usize,
    pub at: CurveSnapAt,
    pub continuity: ContinuityOrder,
    #[serde(default = "default_one_f64")]
    pub scale: f64,
    #[serde(default)]
    pub flip: bool,
}

/// Adjacent surface boundary target constraining one edge of a `Square`/`fillSurface`/`boundaryPatch`
/// to match real cross-boundary derivatives (`G0`/`G1`/`G2`/`G3`) (#4251).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SquareBoundaryConstraint {
    pub slave_edge: SurfaceBoundaryEdge,
    pub master_surface: NurbsSurfacePatch,
    pub master_edge: SurfaceBoundaryEdge,
    pub continuity: ContinuityOrder,
    #[serde(default = "default_one_f64")]
    pub tangent_scale: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param_range: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master_param_range: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master_ref: Option<SurfacingGeometryRef>,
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

/// Associative source reference for a non-adjacent curve segment (sketch or 3D curve) on one
/// side of a `Square`/`boundaryPatch` feature (#4251).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SquareBoundaryCurveSegment {
    pub slave_edge: SurfaceBoundaryEdge,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param_range: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_param_range: Option<[f64; 2]>,
    pub curve_ref: SurfacingGeometryRef,
    /// The continuity with the mirror image, for a curve on the symmetry plane (#4405).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub implied: Option<ContinuityOrder>,
    /// The tangent weight of the implied continuity.
    #[serde(default = "default_one_f64")]
    pub implied_scale: f64,
}

/// Persisted adjacent-surface continuity constraints, associative curve-segment references, and
/// interior guide rails for `Square` / `fillSurface` / `boundaryPatch` evaluation (#4251).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SquareBoundaryOptions {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<SquareBoundaryConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guide_rails: Vec<NurbsCurve3D>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guide_rail_refs: Vec<SurfacingGeometryRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub side_curve_refs: Vec<SquareBoundaryCurveSegment>,
    /// The chosen continuity at each input edge, in the order of the input references (#4405).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edge_orders: Vec<ContinuityOrder>,
}

impl SquareBoundaryOptions {
    /// Return `true` when no adjacent constraints, guide rails, or curve-segment refs are configured.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SquareBoundaryOptions;
    /// assert!(SquareBoundaryOptions::default().is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.constraints.is_empty()
            && self.guide_rails.is_empty()
            && self.side_curve_refs.is_empty()
    }

    /// Bind the references of the boundary to the identities in `snapshot`.
    pub(super) fn bind_ids(&mut self, snapshot: &crate::history::DocumentSnapshot) {
        let masters = self.constraints.iter_mut();
        let masters = masters.filter_map(|side| side.master_ref.as_mut());
        let sides = self
            .side_curve_refs
            .iter_mut()
            .map(|side| &mut side.curve_ref);
        for reference in masters.chain(&mut self.guide_rail_refs).chain(sides) {
            reference.bind_ids(snapshot);
        }
    }

    /// Return `true` when adjacent-surface continuity constraints or guide rails require
    /// constrained Coons evaluation rather than standalone square evaluation.
    pub(crate) fn has_eval_constraints(&self) -> bool {
        !self.constraints.is_empty() || !self.guide_rails.is_empty()
    }
}

/// Evaluation options persisted on a `SurfacingFeatureRecipe` alongside `SurfacingOperation`
/// (`MeshFeatureOptions` for `#4258` and `SquareBoundaryOptions` for `#4251`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SurfacingEvalOptions {
    pub mesh_options: Option<MeshFeatureOptions>,
    pub boundary_options: Option<SquareBoundaryOptions>,
}

impl SurfacingEvalOptions {
    /// Wrap optional [`MeshFeatureOptions`] with no boundary constraints.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::{MeshFeatureOptions, SurfacingEvalOptions};
    /// let opts = SurfacingEvalOptions::from_mesh(Some(MeshFeatureOptions::default()));
    /// assert!(opts.mesh_options.is_some());
    /// ```
    pub fn from_mesh(mesh_options: Option<MeshFeatureOptions>) -> Self {
        Self {
            mesh_options,
            boundary_options: None,
        }
    }
}

/// Deformation tool kind stored on `SurfacingOperation::DeformSurface`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfacingDeformKind {
    LatticeFfd,
    Bend,
    Twist,
    Taper,
    Stretch,
}

impl SurfacingDeformKind {
    /// Default Model Browser feature name prefix for this deform kind.
    pub fn default_feature_prefix(self) -> &'static str {
        match self {
            Self::LatticeFfd => "LatticeFfd",
            Self::Bend => "BendDeform",
            Self::Twist => "TwistDeform",
            Self::Taper => "TaperDeform",
            Self::Stretch => "StretchDeform",
        }
    }

    /// Model Browser display kind label for this deform kind.
    pub fn browser_kind_name(self) -> &'static str {
        match self {
            Self::LatticeFfd => "Lattice FFD",
            Self::Bend => "Bend Deform",
            Self::Twist => "Twist Deform",
            Self::Taper => "Taper Deform",
            Self::Stretch => "Stretch Deform",
        }
    }
}

pub(super) fn default_planarity_tol() -> f64 {
    crate::tolerances::PLANARITY_SEW_TOL
}
pub(super) fn default_fair_iterations() -> usize {
    10
}
pub(super) fn default_lock_boundary() -> bool {
    true
}
pub(super) fn default_subd_levels() -> usize {
    2
}
pub(super) fn default_true() -> bool {
    true
}
pub(super) fn default_edge_influence() -> f64 {
    1.0
}
pub(super) fn is_true(v: &bool) -> bool {
    *v
}
pub(super) fn is_default_edge_influence(v: &f64) -> bool {
    (*v - 1.0).abs() <= crate::tolerances::SINGULARITY_TOL
}
pub(super) fn is_zero_f64(v: &f64) -> bool {
    v.abs() <= crate::tolerances::SINGULARITY_TOL
}
pub(super) fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

/// Persisted mesh/fit surfacing options (`solid` body mode and explicit `fitSurface` UV counts).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MeshFeatureOptions {
    #[serde(default)]
    pub solid: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_spans: Option<[usize; 2]>,
}

/// Mesh processing / reverse-engineering tool kind stored on `SurfacingOperation::MeshSurface`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfacingMeshKind {
    NurbsToMesh,
    MeshSmooth,
    MeshReduce,
    MeshHoleFill,
    MeshOffset,
    FitNurbsFromMesh,
    MeshWeld,
    MeshStitch,
    MeshMerge,
}

impl SurfacingMeshKind {
    /// Default Model Browser feature name prefix for this mesh kind.
    pub fn default_feature_prefix(self) -> &'static str {
        match self {
            Self::NurbsToMesh => "NurbsToMesh",
            Self::MeshSmooth => "MeshSmooth",
            Self::MeshReduce => "MeshReduce",
            Self::MeshHoleFill => "MeshHoleFill",
            Self::MeshOffset => "MeshOffset",
            Self::MeshWeld => "MeshWeld",
            Self::MeshStitch => "MeshStitch",
            Self::MeshMerge => "MeshMerge",
            Self::FitNurbsFromMesh => "FitNurbsFromMesh",
        }
    }

    /// Model Browser display kind label for this mesh kind.
    pub fn browser_kind_name(self) -> &'static str {
        match self {
            Self::NurbsToMesh => "NURBS to Mesh",
            Self::MeshSmooth => "Mesh Smooth",
            Self::MeshReduce => "Mesh Reduce",
            Self::MeshHoleFill => "Mesh Hole Fill",
            Self::MeshOffset => "Mesh Offset",
            Self::MeshWeld => "Mesh Weld Vertices",
            Self::MeshStitch => "Mesh Stitch",
            Self::MeshMerge => "Mesh Merge",
            Self::FitNurbsFromMesh => "Fit NURBS from Mesh",
        }
    }
}

/// The labels of the alignment of a surface and of a curve.
const SYMMETRY_ALIGN: (&str, &str) = ("SymmetryPlaneAlign", "Symmetry Plane Align");

impl super::SurfacingOperation {
    fn primary_labels(&self) -> Option<(&'static str, &'static str)> {
        Some(match self {
            Self::Skin { .. } => ("Skin", "Skin"),
            Self::Network { .. } => ("NetworkSurface", "Network Surface"),
            Self::Rail { .. } => ("Rail", "Rail"),
            Self::Square { .. } => ("Square", "Square"),
            Self::Revolve { .. } => ("Revolve", "Surface Revolve"),
            Self::PrimitivePlane { .. }
            | Self::PrimitiveCylinder { .. }
            | Self::PrimitiveSphere { .. }
            | Self::PrimitiveCone { .. }
            | Self::PrimitiveTorus { .. }
            | Self::PrimitiveCube { .. } => ("SurfacePrimitive", "Surface Primitive"),
            Self::SetPlanar { .. } => ("SetPlanar", "Set Planar"),
            Self::SurfaceOffset { .. } => ("SurfaceOffset", "Surface Offset"),
            Self::FreeformBlend { .. } => ("FreeformBlend", "Freeform Blend"),
            _ => return None,
        })
    }

    fn delegated_labels(&self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Curve3D { kind, .. } => {
                Some((kind.default_feature_prefix(), kind.browser_kind_name()))
            }
            Self::ProjectedCurves { on_surface, .. } => Some(match on_surface {
                true => ("CurveOnSurface", "Curve on Surface"),
                false => ("ProjectedCurve", "Projected Curve"),
            }),
            Self::DeformSurface { kind, .. } => {
                Some((kind.default_feature_prefix(), kind.browser_kind_name()))
            }
            Self::MeshSurface { kind, .. } => {
                Some((kind.default_feature_prefix(), kind.browser_kind_name()))
            }
            Self::CurveOnSurface { .. } => Some(("CurveOnSurface", "Curve on Surface")),
            Self::ContourSections { .. } => Some(("Contour", "Contour")),
            _ => self.object_labels(),
        }
    }

    fn object_labels(&self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::PlacedCopy { .. } => Some(("Copy", "Copy")),
            Self::ScaledObject { .. } => Some(("Scale", "Scale")),
            _ => None,
        }
    }

    fn secondary_labels(&self) -> (&'static str, &'static str) {
        if let Some(pair) = self.delegated_labels() {
            return pair;
        }
        match self {
            Self::Flange { .. } => ("Flange", "Flange"),
            Self::SurfaceFillet { .. } => ("SurfaceFillet", "Surface Fillet"),
            Self::TrimSurface { .. } => ("TrimSurface", "Trim Surface"),
            Self::UntrimSurface { .. } => ("UntrimSurface", "Untrim Surface"),
            Self::ExtendSurface { .. } => ("ExtendSurface", "Extend Surface"),
            Self::AlignSurface { .. } => ("AlignSurface", "Align Surface"),
            Self::RebuildSurface { .. } => ("RebuildSurface", "Rebuild Surface"),
            Self::FairSurface { .. } => ("FairSurface", "Fair Surface"),
            Self::SymmetryPlaneAlign { .. } | Self::SymmetryAlignCurve { .. } => SYMMETRY_ALIGN,
            Self::ReverseUv { .. } => ("ReverseSurfaceUv", "Reverse Surface UV"),
            Self::SubdSurface { .. } => ("SubdSurface", "SubD Surface"),
            _ => ("CV Sculpt", "CV Sculpt"),
        }
    }

    /// Default Model Browser feature name prefix (e.g. `Skin1`, `SurfaceFillet1`, `SubdSurface1`).
    pub fn default_feature_prefix(&self) -> &'static str {
        self.primary_labels()
            .unwrap_or_else(|| self.secondary_labels())
            .0
    }

    /// Model Browser display kind label for this surfacing operation.
    pub fn browser_kind_name(&self) -> &'static str {
        self.primary_labels()
            .unwrap_or_else(|| self.secondary_labels())
            .1
    }
}
