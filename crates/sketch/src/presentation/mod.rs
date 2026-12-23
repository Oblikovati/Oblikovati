// SPDX-License-Identifier: GPL-2.0-only
//! Pure sketch presentation tessellation (committed display, hover feedback, previews) (#4308).

mod blocks;
mod committed;
mod curvature;
mod display;
mod entity_style;
mod preview;
mod spatial;
mod spatial_pick;
mod spline_handles;
mod spline_polygon;
mod types;

#[cfg(test)]
mod presentation_tests;

pub(crate) use committed::ResolvedFrame;
pub use display::{hover_still_valid, sample_display_batch, sample_hover_primitives};
pub(crate) use preview::SketchClickStrokes;
pub use types::{
    SketchLineStyle, SketchOverlayPalette, SketchPointStyle, SketchRenderBatch,
    SketchRenderDecline, SketchRenderItem, SketchRenderPrimitive, ViewportSketchBlock,
    ViewportSketchCurvature, ViewportSketchDisplay, ViewportSketchFeedback, ViewportSketchHover,
    ViewportSketchSelection, WrappedCylinderFrame,
};
