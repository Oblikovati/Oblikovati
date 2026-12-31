// SPDX-License-Identifier: GPL-2.0-only
//! Atomic restyling of committed sketch display, hover, preview, and spatial overlays (#4308).

use super::{
    RenderView, sketch_display::SketchDisplayOverlay, sketch_hover::SketchHoverOverlay,
    sketch_preview::SketchPreviewOverlay,
};
use oblikovati_command_core::{SketchOverlayPalette, SketchRenderBatch};

struct RestyledOverlays {
    sketches: SketchDisplayOverlay,
    preview: SketchPreviewOverlay,
    hover: SketchHoverOverlay,
    spatial: Option<super::spatial_preview::SpatialPreviewOverlay>,
}

impl RenderView {
    pub(crate) fn set_sketch_palette(
        &mut self,
        palette: &SketchOverlayPalette,
    ) -> Result<bool, String> {
        if self.sketch_palette == *palette {
            return Ok(false);
        }
        let deflection = self.sketch_deflection()?;
        let restyled = self.build_restyled_overlays(deflection, palette)?;
        self.publish_restyled_overlays(restyled, palette);
        Ok(true)
    }

    fn build_restyled_overlays(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<RestyledOverlays, String> {
        let (overlay, hover_primitives) = self.sample_palette_overlay(deflection, palette)?;
        let sketches = self.build_palette_sketches(overlay, deflection, palette)?;
        let preview = self.build_palette_preview(deflection, palette)?;
        let hover = SketchHoverOverlay::build(&self.viewer, &hover_primitives)?;
        let spatial = self.build_palette_spatial(palette)?;
        Ok(RestyledOverlays {
            sketches,
            preview,
            hover,
            spatial,
        })
    }

    fn build_palette_preview(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchPreviewOverlay, String> {
        let src = self.preview.source.as_deref();
        SketchPreviewOverlay::build_from_source(&self.viewer, src, deflection, &palette.preview)
    }

    fn build_palette_spatial(
        &self,
        palette: &SketchOverlayPalette,
    ) -> Result<Option<crate::renderer::spatial_preview::SpatialPreviewOverlay>, String> {
        self.spatial_preview
            .as_ref()
            .map(|p| p.restyled(&self.viewer, &palette.preview))
            .transpose()
    }

    fn build_palette_sketches(
        &self,
        overlay: SketchRenderBatch,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchDisplayOverlay, String> {
        Ok(SketchDisplayOverlay::build_from_overlay(
            &self.viewer,
            overlay,
            self.sketches.last_revision,
            deflection,
            palette,
            self.sketches.replaced_text,
            &self.picture_stage()?,
        ))
    }

    fn sample_palette_overlay(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<
        (
            SketchRenderBatch,
            Vec<oblikovati_command_core::SketchRenderPrimitive>,
        ),
        String,
    > {
        match self.sketches.source.as_ref() {
            Some(source) => {
                let hover = source.sample_hover(deflection, palette)?;
                let display = source.sample_display(deflection, palette)?;
                Ok((display, hover))
            }
            None => Ok((SketchRenderBatch::default(), Vec::new())),
        }
    }

    fn publish_restyled_overlays(
        &mut self,
        mut restyled: RestyledOverlays,
        palette: &SketchOverlayPalette,
    ) {
        // Build all replacements before publishing any so a declined preview keeps all old overlays.
        restyled.sketches.source = self.sketches.source.take();
        restyled.preview.source = self.preview.source.take();
        restyled.sketches.show();
        restyled.preview.show();
        self.sketches = restyled.sketches;
        if let Some(preview) = &restyled.spatial {
            preview.show();
        }
        self.spatial_preview = restyled.spatial;
        self.preview = restyled.preview;
        self.replace_sketch_hover(restyled.hover);
        self.sketch_palette = palette.clone();
    }
}
