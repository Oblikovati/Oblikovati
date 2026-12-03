// SPDX-License-Identifier: GPL-2.0-only
//! Advanced surfacing P0 foundations: construction aids, pivot metadata, NURBS body inspection,
//! and the shared Class-A tool contract (Milestone M49, #4248).

pub mod construction;
pub mod pivot;
pub mod primary_surfaces;
pub mod tool_contract;

pub use construction::{
    ConstructionAidRegistry, ConstructionPlaneAid, ConstructionPlaneMode, ConstructionPointAid,
    ConstructionVectorAid,
};
pub use pivot::{NurbsBodyInspection, ObjectPivot};
pub use tool_contract::{
    ClassAContinuityTolerances, ClassAToolLifecycle, ContinuityOrder, SurfaceStructureMode,
};
