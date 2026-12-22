// SPDX-License-Identifier: GPL-2.0-only
//! Host-injected samplers of 2D and 3D sketch strokes (#4308).

use oblikovati_api::types::Rgba;
use oblikovati_command_core::{SketchOverlayPalette, SketchRenderBatch, SketchRenderPrimitive};

/// Host-supplied sampler that converts committed sketch state and hover feedback into
/// pure viewport primitives whenever deflection or palette changes.
pub trait ViewportSketchOverlaySource: Send {
    /// Monotonic revision token for cache reuse when source, selection, and hover are unchanged.
    fn revision(&self) -> u64;
    /// Sample committed sketch items and local declines at `deflection` with `palette`.
    fn sample_display(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String>;
    /// Sample transient hover primitives at `deflection` with `palette`.
    fn sample_hover(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<Vec<SketchRenderPrimitive>, String>;
}

/// Host-supplied sampler that converts transient sketch previews into pure viewport primitives
/// whenever deflection or preview color changes.
pub trait ViewportSketchPreviewSource: Send {
    /// Monotonic revision token for cache reuse when the active preview is unchanged.
    fn revision(&self) -> u64;
    /// Sample transient preview primitives at `deflection` using `color`.
    fn sample_preview(
        &self,
        deflection: f64,
        color: &Rgba,
    ) -> Result<Vec<SketchRenderPrimitive>, String>;
    /// Optional committed text entity `(sketch_id, entity_id)` hidden while this preview is active.
    fn replaced_text(&self) -> Option<(u64, u64)> {
        None
    }
}
