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
mod face_names;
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
mod mesh_curves;
mod mesh_kinds;
mod mesh_sizes;
mod network;
mod object_copy;
mod operation;
mod parameter_links;
mod picked_cages;
mod planar_rule;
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
pub(crate) use cage_thicken::{cage_of_feature, source_cage, to_operation as cage_operation};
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
pub(crate) use live_inputs::{
    LiveInputs, edge_identity, edge_nurbs, face_identity, face_nurbs, nurbs_from_bspline_curve,
};
pub use mesh_curves::MeshCurveTool;
pub(crate) use mesh_curves::curves_on_meshes;
pub(crate) use mesh_kinds::BOTH_PIECES;
pub use mesh_kinds::{MeshFeatureOptions, MeshToolInputs, SurfacingMeshKind};
pub(crate) use network::join_profile;
pub(crate) use object_copy::{copy_operation, object_body};
pub use operation::SurfacingOperation;
pub(crate) use primitive_cages::{edited_cage, form_cage, layer_sizes};
pub(crate) use replacement_chain::current_body;
#[cfg(test)]
pub use resolve::apply_parameter_expressions;
pub(crate) use resolve::orient_square_quad_curves;
pub(crate) use resolve_mesh_subd::{CageTuple, faceted_mesh, mesh_of_body, patch_to_triangle_mesh};
pub(crate) use resolve_offset::{offset_operation, selected_face, surface_and_trim};
pub use side_outputs::{OutputRole, SideOutput};
pub(crate) use sketch_curves::{sketch2d_curves, spatial_sketch_curves};
pub use surface_curve::{SurfaceCurvePoints, SurfaceCurveShape};
pub(crate) use trim_tool::ToolReferences;
pub use trim_tool::{SurfaceTrimTool, TrimRegions, TrimStage};
