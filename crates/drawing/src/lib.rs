// SPDX-License-Identifier: GPL-2.0-only
//! Drawing Bounded Context: encapsulated `DrawingDocument` aggregate root, sheets, views,
//! annotations, styles, exact `martensite-tkhlr` HLR projection over `EvaluatedPart` and
//! `EvaluatedAssembly`, `.opd` `DrawingCodec`, and `DrawingCommandSlice` registry.

#[cfg(test)]
use base64 as _;
#[cfg(test)]
use oblikovati_sketch as _;

mod codec;
mod model;
mod models;
mod policy;
mod presentation;
mod projection;
#[cfg(test)]
mod projection_tests;
mod shaded;
mod slices;
mod tolerances;
mod view_frame;
#[cfg(test)]
mod view_frame_tests;
// --- Narrow Public Bounded-Context Facade (17 items <= 30 ceiling) ---
pub use codec::{DrawingCodec, SavedDrawingLine, SavedDrawingView, SavedDrawingViews};
pub use model::{DrawingBaseViewDefinition, DrawingDocument, DrawingPartsListRow, DrawingRecipe};
pub use models::{DrawingModel, DrawingModels};
pub use policy::{DISPLAY_MESH, modelling_policy};
pub use projection::{DrawingProjectionService, ProjectedDrawingView};
pub use shaded::ShadedDrawingTriangle;
pub use slices::{
    BaselineLayout, DRAWING_COMMAND_METHODS, DrawingCommandKind, DrawingCommandSlice,
    DrawingSheetModel,
};
