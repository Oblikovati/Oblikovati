// SPDX-License-Identifier: GPL-2.0-only
//! `oblikovati-sketch` Bounded Context: `Sketch2D`, `Sketch3D`, `DocumentSketches`,
//! Martensite 2D/3D Shared Kernel geometry, `.opd` codec, and exhaustive `FeatureSlice` tools.

mod model2d;
mod model3d;
mod profile_eval;
mod slices;
mod tool_catalog;
mod wire;

pub use model2d::{
    Sketch2D, SketchConstraint, SketchConstraintKind, SketchEntity2D, SketchPickWitness,
    SketchPlane, SketchPoint2, SketchSolveReport, SolvedSketchProfile,
};
pub use model3d::{DocumentSketches, Sketch3D, SketchEntity3D, SolvedSketchCurve};
pub use slices::{register_sketch_slices, start_sketch_tool};
pub use tool_catalog::SketchToolKind;
pub use wire::handle_sketch_wire;
