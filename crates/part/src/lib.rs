// SPDX-License-Identifier: GPL-2.0-only
//! `oblikovati-part` Bounded Context: `PartDocument` Aggregate Root, `PartFeatureGraph`,
//! single checkpointed `PartEvaluationService` over Martensite Shared Kernel, and FeatureSlices.

mod document;
mod features;
mod graph;
mod martensite_ops;
mod martensite_primitives;

pub use document::{
    EvaluatedPart, FeatureHealth, ModelStateMembers, PartDesignViews, PartDocument,
    PartEvaluationService,
};
pub use features::{
    PartFeatureSlice, edit_feature_tool, part_feature_slice, register_part_commands,
    wire::{dispatch_part_wire, part_wire_methods},
};
pub use graph::{
    BooleanOp, ChamferRecipe, DeleteBodyRecipe, ExtrudeRecipe, FilletRecipe, HoleRecipe,
    LoftRecipe, MoveBodyRecipe, PartFeatureGraph, PartFeatureKind, PartFeaturePayload,
    PartFeatureRecipe, PatternRecipe, RevolveRecipe, ShellRecipe, SweepRecipe, WorkAxisRecipe,
    WorkPlaneKind, WorkPlaneRecipe, WorkPointRecipe,
};
pub use martensite_primitives::{BodyMassProperties, EvaluatedBody};
