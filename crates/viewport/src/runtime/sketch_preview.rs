// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::ViewportSketchPreviewSource;

impl Viewport {
    /// Replace or clear the transient authoring preview sampler.
    /// Example: `viewport.set_sketch_preview_source(None)?` after commit.
    pub fn set_sketch_preview_source(
        &mut self,
        source: Option<Box<dyn ViewportSketchPreviewSource>>,
    ) -> Result<bool, String> {
        self.update_overlay(|render| render.set_sketch_preview_source(source))
    }

    pub(super) fn refresh_sketch_preview(&mut self) -> Result<(), String> {
        self.update_overlay(RenderView::refresh_sketch_preview)
            .map(|_| ())
    }
}
