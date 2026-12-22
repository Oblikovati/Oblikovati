// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::ViewportSketchOverlaySource;
use oblikovati_command_core::{SketchOverlayPalette, SketchRenderDecline};

impl Viewport {
    /// Replace or clear the committed sketch and hover overlay sampler without touching solids.
    /// Example: `viewport.set_sketch_overlay_source(Some(source))?` after a document or hover change.
    pub fn set_sketch_overlay_source(
        &mut self,
        source: Option<Box<dyn ViewportSketchOverlaySource>>,
    ) -> Result<bool, String> {
        self.update_overlay(|render| render.set_sketch_overlay_source(source))
    }

    /// Restyle existing committed, hover, preview, and spatial overlays together.
    /// Example: `viewport.set_sketch_palette(&palette)?`.
    pub fn set_sketch_palette(&mut self, palette: &SketchOverlayPalette) -> Result<bool, String> {
        self.update_overlay(|render| render.set_sketch_palette(palette))
    }

    /// Inspect every local display failure recorded during the latest overlay submission.
    /// Example: `viewport.sketch_overlay_declines()?` for visible health feedback.
    pub fn sketch_overlay_declines(&self) -> Result<&[SketchRenderDecline], String> {
        Ok(self.live()?.sketch_declines())
    }

    pub(super) fn refresh_sketch_display(&mut self) -> Result<(), String> {
        self.update_overlay(RenderView::refresh_sketch_display)
            .map(|_| ())
    }
}
