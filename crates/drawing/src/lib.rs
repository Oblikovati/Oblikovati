// SPDX-License-Identifier: GPL-2.0-only
//! Drawing Bounded Context: encapsulated `DrawingDocument` aggregate root, sheets, views,
//! annotations, styles, exact `martensite-tkhlr` HLR projection over `EvaluatedPart` and
//! `EvaluatedAssembly`, `.opd` `DrawingCodec`, and `DrawingCommandSlice` registry.

#[cfg(test)]
use base64 as _;
#[cfg(test)]
use oblikovati_sketch as _;

mod break_out;
mod break_view;
mod codec;
mod crop_view;
mod detail;
mod model;
mod policy;
mod projection;
#[cfg(test)]
mod projection_tests;
mod section;
mod shaded;
mod slice_view;
mod slices;
mod tolerances;
#[cfg(test)]
mod wire_parity_tests;

// --- Narrow Public Bounded-Context Facade (29 items <= 30 ceiling) ---
pub use break_out::{BreakOutBoundaryGeometry, build_break_out_boundaries};
pub use break_view::{BreakBoundaryLines, apply_view_breaks, build_break_boundary_polyline};
pub use codec::{DrawingCodec, SavedDrawingLine, SavedDrawingView, SavedDrawingViews};
pub use crop_view::{CropBoundaryGeometry, apply_view_crop, build_crop_boundary_polyline};
pub use detail::{
    clip_detail_lines, clip_detail_shaded, detail_extents_mm, detail_projection_view,
};
pub use model::{DrawingBaseViewDefinition, DrawingDocument, DrawingRecipe};
pub use policy::{DISPLAY_MESH, modelling_policy};
pub use projection::{DrawingProjectionService, ProjectedDrawingView};
pub use section::SectionProjectionOutput;
pub use shaded::ShadedDrawingTriangle;
pub use slice_view::{SliceLineGeometry, build_slice_lines};
pub use slices::{DRAWING_COMMAND_METHODS, DrawingCommandKind, DrawingCommandSlice};

/// Temporary narrow bridge for legacy horizontal crates (`model`, `persistence`, `automation`)
/// during the M50 Strangler-Fig cutover; forbidden in all non-legacy crates by `archguard`.
#[doc(hidden)]
pub mod legacy {
    pub mod model {
        pub use crate::model::*;
    }
}
