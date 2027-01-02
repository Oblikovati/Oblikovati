// SPDX-License-Identifier: GPL-2.0-only
//! First-class Part `SurfacingFeature` definition, strict `.opd` recipe, and evaluation inputs
//! (Milestone M49 Steps 2, 6B-1, 7B; #4251, #4252, #4253, #4254, #4257, #4261).

mod aligned_pair;
pub mod analytic_promote;
mod analytic_promote_sketch;
mod attach;
mod cage_combine;
mod cage_edit;
mod cage_revolve;
mod cage_targets;
mod cage_thicken;
mod cage_tool;
mod checked_body;
mod contour_sections;
mod curve_edit_recipe;
mod curve_kind;
mod curve_parents;
mod curve_pieces;
mod curve_projection;
mod curve_shapes;
pub mod cv_sculpt;
mod cv_sculpt_symmetry;
mod definition;
mod detach;
mod edge_crease;
mod edited_surface;
mod eval;
mod eval_ext;
mod eval_helpers;
mod eval_mesh;
mod eval_mesh_edit;
mod eval_ops;
mod eval_ops_prim;
mod eval_primitives;
mod eval_rail;
mod last_mesh_edit;
pub(crate) use eval_rail::rail_side;
mod eval_square;
mod followed_axis;
mod form_names;
mod freeform_grid;
mod freeform_promote;
mod implied_symmetry;
pub mod inputs;
mod inputs_face_key;
mod inputs_resolve;
pub mod kinds;
mod live_inputs;
mod mesh_kinds;
mod mesh_sizes;
mod network;
mod object_copy;
mod parameter_links;
mod picked_cages;
mod primitive_cages;
mod replaced_source;
mod replacement_chain;
mod resolve;
mod resolve_boundary;
mod resolve_curve_tools;
mod resolve_curves;
mod resolve_mesh_subd;
mod resolve_offset;
mod resolve_params;
mod resolve_pieces;
pub(crate) mod rolled_edge;
mod side_outputs;
mod sketch_curves;
mod stored_plane;
mod surface_curve;
#[cfg(test)]
mod tests;
mod trim_tool;

pub(crate) use cage_combine::MirrorSource;
pub use cage_combine::{CageBridge, CageMirror};
pub use cage_edit::CageEdit;
pub use cage_revolve::CageRevolve;
pub(crate) use cage_targets::CageTargets;
pub use cage_thicken::CageThicken;
pub(crate) use cage_thicken::to_operation as cage_operation;
pub(crate) use cage_thicken::{cage_of_feature, source_cage};
pub use cage_tool::{BridgeForm, BridgeProfile, CageCutPoint, CagePick, CageTool, CageToolUse};
pub use contour_sections::{SectionCurve, SectionPlanes};
pub(crate) use contour_sections::{section_plane, sectioned_surfaces};
pub use curve_edit_recipe::{CurveEditRecipe, CurveReshape, IsoLine};
pub use curve_kind::SurfacingCurveKind;
pub use curve_parents::CurveParents;
pub use curve_projection::{CurveProjection, ProjectionVector};
pub use curve_shapes::{KeypointForm, KeypointShape};
pub use cv_sculpt::{CvSculptOffset, CvSculptReach, local_cv_uvn_frame};
pub use definition::{
    ResolvedSurfacingFeature, SurfacingFeatureDefinition, SurfacingFeatureRecipe,
};
pub use detach::DetachRecipe;
pub use edge_crease::SubdEdgeCrease;
pub(crate) use eval_helpers::to_edge_side;
pub(crate) use eval_mesh_edit::{FLAT_PATCH, OFFSET_SHELL, edited_mesh, measured_edit};
pub(crate) use form_names::{FORM_TAG, is_old_form_name, old_form_cause};
pub(crate) use freeform_grid::{GridSpacing, grid_cage};
pub use freeform_promote::freeform_to_subd_cage;
#[cfg(test)]
pub use inputs::resolve_surface_body_ref;
pub use inputs::{
    SurfacingGeometryRef, SurfacingInputRefs, resolve_curve_ref, resolve_surface_ref,
    resolve_work_plane_ref,
};
pub(crate) use inputs_face_key::producer_of_key;
pub(crate) use inputs_resolve::{resolve_curve_ref_before, resolve_surface_body_ref_before};
pub use kinds::{
    CurveSnapAt, CurveSnapRecipe, SquareBoundaryConstraint, SquareBoundaryCurveSegment,
    SquareBoundaryOptions, SurfacingDeformKind, SurfacingEvalOptions,
};
pub(crate) use last_mesh_edit::MeasuredMesh;
pub(crate) use live_inputs::{LiveInputs, edge_identity, edge_nurbs, nurbs_from_bspline_curve};
pub use mesh_kinds::{MeshFeatureOptions, MeshToolInputs, SurfacingMeshKind};
pub(crate) use network::join_profile;
pub(crate) use object_copy::{copy_operation, object_body};
pub(crate) use primitive_cages::{edited_cage, form_cage, layer_sizes};
pub(crate) use replacement_chain::current_body;
#[cfg(test)]
pub use resolve::apply_parameter_expressions;
pub(crate) use resolve::orient_square_quad_curves;
pub(crate) use resolve_mesh_subd::{CageTuple, faceted_mesh, mesh_of_body, patch_to_triangle_mesh};
pub(crate) use resolve_offset::{offset_operation, surface_and_trim};
pub use side_outputs::{OutputRole, SideOutput};
pub(crate) use sketch_curves::{sketch2d_curves, spatial_sketch_curves};
pub use surface_curve::{SurfaceCurvePoints, SurfaceCurveShape};
pub use trim_tool::SurfaceTrimTool;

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
use kinds::{
    default_edge_influence, default_fair_iterations, default_lock_boundary, default_planarity_tol,
    default_subd_levels, default_true, is_default_edge_influence, is_true, is_zero_f64, is_zero_u8,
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
