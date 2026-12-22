// SPDX-License-Identifier: GPL-2.0-only
//! Pure sketch presentation tessellation (committed display, hover feedback, previews) (#4308).

mod blocks;
mod curvature;
mod display;
mod entity_style;
mod preview;
mod spline_handles;
mod spline_polygon;
mod types;

#[cfg(test)]
mod presentation_tests;

pub use display::{hover_still_valid, sample_display_batch, sample_hover_primitives};
pub use preview::sample_preview_primitives;
pub use types::{
    SketchLineStyle, SketchOverlayPalette, SketchPointStyle, SketchRenderBatch, SketchRenderItem,
    SketchRenderPrimitive, ViewportSketchBlock, ViewportSketchCurvature, ViewportSketchDecline,
    ViewportSketchDisplay, ViewportSketchFeedback, ViewportSketchHover, ViewportSketchPreview,
    ViewportSketchSelection, WrappedCylinderFrame,
};
