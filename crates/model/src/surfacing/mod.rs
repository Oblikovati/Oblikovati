// SPDX-License-Identifier: GPL-2.0-only
//! Advanced surfacing foundations and 3D NURBS, keypoint, and Class-A blend curves
//! (Milestone M49, #4248, #4250).

pub mod blend_curve;
pub mod construction;
pub mod curves;
mod curves_math;
pub mod keypoint_curves;
pub mod pivot;
pub mod tool_contract;

pub use blend_curve::{
    BlendCurveSpec, BlendEndpointState, CurveEnd, CurveJunctionContinuity, build_blend_curve,
    measure_curve_junction_continuity,
};
pub use construction::{
    ConstructionAidRegistry, ConstructionPlaneAid, ConstructionPlaneMode, ConstructionPointAid,
    ConstructionVectorAid,
};
pub use curves::NurbsCurve3D;
pub use keypoint_curves::{
    keypoint_arc_three_point, keypoint_circle, keypoint_ellipse, keypoint_line,
};
pub use pivot::{NurbsBodyInspection, ObjectPivot};
pub use tool_contract::{
    ClassAContinuityTolerances, ClassAToolLifecycle, ContinuityOrder, SurfaceStructureMode,
};
