// SPDX-License-Identifier: GPL-2.0-only
//! Advanced surfacing foundations, pivot transforms, symmetry modeling,
//! and 3D NURBS, keypoint, and Class-A blend curves (Milestone M49, #4248, #4249, #4250).

pub mod advanced_ops;
pub mod align_rebuild;
pub mod blend_curve;
pub mod blend_curve_attach;
pub mod curve_tools;
pub mod curves;
mod curves_interp_layout;
mod curves_interp_rational;
pub(crate) mod curves_math;
pub mod curves_options;
mod curves_snap;
mod curves_validate;
pub mod cv_edit;
#[cfg(test)]
mod cv_edit_tests;
mod cv_frames;
pub mod deform;
pub mod fillets_blends;
mod fit_axis;
pub(crate) mod iso_curve;
pub mod keypoint_curves;
pub mod mesh;
pub mod network;
pub mod object_change;
pub mod object_placement;
pub mod pivot;
pub mod primary_surfaces;
mod rigid_pose;
mod section_along_rail;
pub mod subd;
pub(crate) mod surface_jet;
pub(crate) mod surface_joint;
mod symmetric_eigen;
pub mod symmetry;
pub mod tool_contract;
pub mod transform;
pub mod trim_extend;
pub mod uv_directions;

pub use blend_curve::{BlendEndpointState, CurveEnd};
pub use curves::NurbsCurve3D;
pub use curves_options::{CurveSnapConstraint, EditPointInterpRequest, KnotSpacing};
pub(crate) use curves_validate::MAX_DEGREE;
pub use pivot::ObjectPivot;
pub use symmetry::{SurfaceBoundaryEdge, SymmetryPlane, mirror_brep_body_across_plane};
pub use tool_contract::{ClassAContinuityTolerances, ContinuityOrder, SurfaceStructureMode};
pub use transform::{SurfacingTransform, transform_brep_body};
