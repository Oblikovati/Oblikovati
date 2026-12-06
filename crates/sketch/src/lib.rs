// SPDX-License-Identifier: GPL-2.0-only
//! Oblikovati Sketch Bounded Context: 2D/3D parametric sketch aggregates, validated `SketchPlane`,
//! direct Martensite Shared Kernel profile/curve evaluation, private `.opd` sketch codecs,
//! and exhaustive vertical `FeatureSlice` registrations for all 27 tools and 11 constraints.

mod codec;
mod document;
mod error;
mod kernel;
mod plane;
mod settings;
mod sketch2d;
mod sketch3d;
mod slices;

pub use codec::SketchCodec;
pub use document::DocumentSketches;
pub use error::SketchError;
pub use kernel::{
    PlanarSplineDefinition, PlanarSplineSample, SketchKernelService, SketchPickWitness,
    SolvedSketchCurve, SolvedSketchProfile,
};
pub use plane::{
    SketchFrameAlignment, SketchFrameAxis, SketchPlane, SketchPlaneOptions, SketchPlaneRecipe,
};
pub use settings::{SketchInferenceError, SketchSettingsService};
pub use sketch2d::{Sketch2D, SketchConstraint, SketchEntity, SketchId, SketchSolveReport};
pub use sketch3d::Sketch3D;
pub use slices::{
    SketchConstraintKind, SketchConstraintRecipe, SketchConstraintSlice, SketchEvalContext,
    SketchEvalOutput, SketchToolKind, SketchToolRecipe, SketchToolSlice, register_sketch_bindings,
    register_sketch_slices,
};
