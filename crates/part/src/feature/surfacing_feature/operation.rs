// SPDX-License-Identifier: GPL-2.0-only
//! The operation of a surface feature, as the document keeps it: one variant for each tool.

use super::kinds::{
    default_edge_influence, default_fair_iterations, default_lock_boundary, default_planarity_tol,
    default_subd_levels, default_true, is_default_edge_influence, is_true, is_zero_f64, is_zero_u8,
};
use super::{
    CurveParents, CvSculptOffset, CvSculptReach, MeshToolInputs, SectionCurve, SectionPlanes,
    SubdEdgeCrease, SurfaceCurveShape, SurfaceTrimTool, SurfacingCurveKind, SurfacingDeformKind,
    SurfacingMeshKind, TrimRegions,
};
use crate::feature::{FeatureId, non_parametric_base::BrepBodyModel};
use crate::surfacing::{
    ContinuityOrder, NurbsCurve3D,
    advanced_ops::OffsetRecipe,
    align_rebuild::AlignSurfaceOptions,
    fillets_blends::{FlangeSpec, FreeformBlendSpec, RolledEdgeSpec, SurfaceFilletSpec},
    mesh::TriangleMesh,
    primary_surfaces::{NurbsSurfacePatch, RevolveTurn, SkinOptions, SquareFill, rail::RailShape},
    symmetry::SurfaceBoundaryEdge,
    trim_extend::{ExtendMode, TrimKeepRegion},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
    /// A surface through a grid of U and V curves.
    Network {
        u_curves: Vec<NurbsCurve3D>,
        v_curves: Vec<NurbsCurve3D>,
        #[serde(default, skip_serializing_if = "is_zero_f64")]
        crown: f64,
    },
    Skin {
        sections: Vec<NurbsCurve3D>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        options: Option<SkinOptions>,
    },
    Rail {
        profile: NurbsCurve3D,
        /// The generation curves after `profile`, in their order along the rails.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        more_profiles: Vec<NurbsCurve3D>,
        rail_1: NurbsCurve3D,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rail_2: Option<NurbsCurve3D>,
        #[serde(default, skip_serializing_if = "is_zero_f64")]
        crown: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        continuity: Option<ContinuityOrder>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        parallel: bool,
        #[serde(default, skip_serializing_if = "RailShape::is_plain")]
        shape: RailShape,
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
        #[serde(default, skip_serializing_if = "SquareFill::is_plain")]
        fill: SquareFill,
    },
    Revolve {
        profile: NurbsCurve3D,
        axis_origin: [f64; 3],
        axis_dir: [f64; 3],
        angle_rad: f64,
        /// The work axis that gives the two values above. The axes of the part do not move.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        axis_feature: Option<FeatureId>,
        /// A file from before has no options, and keeps its surface.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        turn: Option<RevolveTurn>,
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
        /// Six patches without a pole in place of one surface with two poles.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        no_poles: bool,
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
    /// A curve that the user draws on a surface.
    CurveOnSurface {
        shape: SurfaceCurveShape,
        curve: NurbsCurve3D,
        /// The largest distance in cm between the curve and the surface.
        max_distance: f64,
    },
    /// The section curves of surfaces at parallel planes.
    ContourSections {
        planes: SectionPlanes,
        curves: Vec<SectionCurve>,
    },
    SetPlanar {
        boundary: NurbsCurve3D,
        /// The other closed loops: holes, islands in holes, and surfaces beside the first one.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        more_loops: Vec<NurbsCurve3D>,
        #[serde(default = "default_planarity_tol")]
        planarity_tol: f64,
    },
    SurfaceOffset {
        base_surface: NurbsSurfacePatch,
        /// The trimmed source face as a sheet. A source without an effective trim has none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        base_body: Option<Box<BrepBodyModel>>,
        distance: f64,
        #[serde(default, skip_serializing_if = "OffsetRecipe::is_plain")]
        recipe: OffsetRecipe,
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
    RolledEdge {
        spec: Box<RolledEdgeSpec>,
    },
    TrimSurface {
        base_surface: NurbsSurfacePatch,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        base_body: Option<Box<BrepBodyModel>>,
        tool: SurfaceTrimTool,
        keep: TrimKeepRegion,
        #[serde(default, skip_serializing_if = "TrimRegions::is_default")]
        regions: TrimRegions,
    },
    UntrimSurface {
        body: Box<BrepBodyModel>,
        #[serde(default)]
        face_index: usize,
        /// Remove only the newest trim.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        last_only: bool,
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
    /// A surface that continues in its image at a symmetry plane.
    SymmetryPlaneAlign {
        base_surface: NurbsSurfacePatch,
        align: crate::surfacing::align_rebuild::SymmetryAlign,
    },
    /// A free curve that continues in its image at a symmetry plane.
    SymmetryAlignCurve {
        base_curve: NurbsCurve3D,
        /// The end to align. Without a value it is the end that is nearest to the plane.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        end: Option<crate::surfacing::blend_curve::CurveEnd>,
        align: crate::surfacing::align_rebuild::SymmetryAlign,
    },
    /// The body of another object at a place of its own.
    PlacedCopy {
        body: Box<BrepBodyModel>,
        placement: crate::surfacing::object_placement::ObjectPlacement,
    },
    /// An object with another size in its place, about `pivot`. It replaces its source.
    ScaledObject {
        body: Box<BrepBodyModel>,
        placement: crate::surfacing::object_placement::ObjectPlacement,
        pivot: [f64; 3],
        /// The place of the turn when it is not the place of the scale.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rotate_pivot: Option<[f64; 3]>,
        /// The construction plane that was active; without it the axes of the part.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        axes: Option<crate::surfacing::object_change::ScaleAxes>,
    },
    /// The same surface with other directions of U and V.
    ReverseUv {
        base_surface: NurbsSurfacePatch,
        change: crate::surfacing::uv_directions::UvChange,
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
    /// The projections of one curve. A closed target can have several of them.
    ProjectedCurves {
        curves: Vec<NurbsCurve3D>,
        /// The curves belong to the surface, and are not free curves in space.
        on_surface: bool,
        /// The face of each curve, which gives its key. A file from before #4405 has none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parents: Vec<CurveParents>,
    },
    /// The parts of one curve between its cuts, or the curve that the cuts give.
    CurvePieces {
        kind: SurfacingCurveKind,
        curves: Vec<NurbsCurve3D>,
        parents: Vec<CurveParents>,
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
        #[serde(default, skip_serializing_if = "MeshToolInputs::is_empty")]
        inputs: MeshToolInputs,
    },
    CvSculpt {
        base_surface: NurbsSurfacePatch,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        offsets: Vec<CvSculptOffset>,
        /// How the vertices near each moved one follow it. Without it only the vertices in
        /// `offsets` move.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        falloff: Option<CvSculptReach>,
        /// The other side of this plane gets the same moves.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        symmetry: Option<crate::surfacing::SymmetryPlane>,
    },
}
