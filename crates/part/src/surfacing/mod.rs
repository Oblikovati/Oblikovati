// SPDX-License-Identifier: GPL-2.0-only
//! Advanced surfacing foundations, CV manipulation, pivot transforms, symmetry modeling,
//! and 3D NURBS, keypoint, and Class-A blend curves (Milestone M49, #4248, #4249, #4250).

pub mod advanced_ops;
pub mod align_rebuild;
pub mod blend_curve;
pub mod blend_curve_attach;
pub mod canvas;
pub mod construction;
pub mod curve_tools;
pub mod curves;
mod curves_interp_layout;
mod curves_interp_rational;
pub(crate) mod curves_math;
pub mod curves_options;
mod curves_snap;
pub mod cv_edit;
#[cfg(test)]
mod cv_edit_tests;
mod cv_frame;
pub mod deform;
pub mod diagnostics;
pub mod eval_tools;
pub mod fillets_blends;
pub mod keypoint_curves;
pub mod locators;
pub mod mesh;
pub mod network;
pub mod pivot;
pub mod primary_surfaces;
pub mod studio;
pub mod subd;
pub mod symmetry;
pub mod tool_contract;
pub mod transform;
pub mod trim_extend;

pub use blend_curve::{
    BlendBetweenCurvesOptions, BlendBetweenCurvesResult, BlendCurveSpec, BlendEndpointState,
    CurveEnd, CurveJunctionContinuity, build_blend_between_curves, build_blend_curve,
    closest_curve_endpoints, measure_curve_junction_continuity,
};
pub use construction::{
    ConstructionAidRegistry, ConstructionPlaneAid, ConstructionPlaneMode, ConstructionPointAid,
    ConstructionVectorAid,
};
pub use curves::NurbsCurve3D;
pub use curves_options::{
    CurveSnapConstraint, CvCurveSpec, EditPointCurveSpec, EditPointInterpRequest, KnotSpacing,
};
pub use cv_edit::{
    CvMoveMode, CvWeightEdit, CvWeightTarget, ProportionalFalloff, ProportionalFalloffConfig,
    move_curve_cv, move_hull_column, move_hull_row, move_surface_cv,
};
pub use keypoint_curves::{
    keypoint_arc_three_point, keypoint_circle, keypoint_ellipse, keypoint_line,
};
pub use pivot::{NurbsBodyInspection, ObjectPivot};
pub use symmetry::{
    SurfaceBoundaryEdge, SymmetryLayerState, SymmetryPlane, enforce_symmetry_plane_continuity,
    mirror_brep_body_across_plane,
};
pub use tool_contract::{
    ClassAContinuityTolerances, ClassAToolLifecycle, ContinuityOrder, SurfaceStructureMode,
};
pub use transform::{
    SurfacingTransform, transform_brep_body, transform_bspline_curve, transform_bspline_surface,
};
