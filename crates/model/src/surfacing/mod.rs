// SPDX-License-Identifier: GPL-2.0-only
//! Advanced surfacing P0 foundations: construction aids, pivot metadata, NURBS body inspection,
//! CV manipulation, pivot transforms, symmetry modeling, and the shared Class-A tool contract
//! (Milestone M49, #4248, #4249).

pub mod construction;
pub mod cv_edit;
#[cfg(test)]
mod cv_edit_tests;
mod cv_frame;
pub mod pivot;
pub mod symmetry;
pub mod tool_contract;
pub mod transform;

pub use construction::{
    ConstructionAidRegistry, ConstructionPlaneAid, ConstructionPlaneMode, ConstructionPointAid,
    ConstructionVectorAid,
};
pub use cv_edit::{
    CvMoveMode, CvWeightEdit, CvWeightTarget, ProportionalFalloff, ProportionalFalloffConfig,
    move_curve_cv, move_hull_column, move_hull_row, move_surface_cv,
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
