// SPDX-License-Identifier: GPL-2.0-only
//! Atomic restyling of committed sketch display, hover, preview, and spatial overlays (#4308).

use super::{
    RenderView, sketch_display::SketchDisplayOverlay, sketch_hover::SketchHoverOverlay,
    sketch_preview::SketchPreviewOverlay,
};
use oblikovati_command_core::{SketchOverlayPalette, SketchRenderBatch};

impl RenderView {
    pub(crate) fn set_sketch_palette(
        &mut self,
        palette: &SketchOverlayPalette,
    ) -> Result<bool, String> {
        if self.sketch_palette == *palette {
            return Ok(false);
        }
        let deflection = self.sketch_deflection()?;
        let (overlay, hover_primitives) = match self.sketches.source.as_ref() {
            Some(source) => {
                let hover = source.sample_hover(deflection, palette)?;
                let display = source.sample_display(deflection, palette)?;
                (display, hover)
            }
            None => (SketchRenderBatch::default(), Vec::new()),
        };
        let mut next_sketches = SketchDisplayOverlay::build_from_overlay(
            &self.viewer,
            overlay,
            self.sketches.last_revision,
            deflection,
            palette,
            self.sketches.replaced_text,
        );
        let mut next_preview = SketchPreviewOverlay::build_from_source(
            &self.viewer,
            self.preview.source.as_deref(),
            deflection,
            &palette.preview,
        )?;
        let next_hover = SketchHoverOverlay::build(&self.viewer, &hover_primitives)?;
        let next_spatial = self
            .spatial_preview
            .as_ref()
            .map(|preview| preview.restyled(&self.viewer, &palette.preview))
            .transpose()?;
        // Build all replacements before publishing any so a declined preview keeps all old overlays.
        next_sketches.source = self.sketches.source.take();
        next_preview.source = self.preview.source.take();
        next_sketches.show();
        next_preview.show();
        self.sketches = next_sketches;
        if let Some(preview) = &next_spatial {
            preview.show();
        }
        self.spatial_preview = next_spatial;
        self.preview = next_preview;
        self.replace_sketch_hover(next_hover);
        self.sketch_palette = palette.clone();
        Ok(true)
    }
}
