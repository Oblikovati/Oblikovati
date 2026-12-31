// SPDX-License-Identifier: GPL-2.0-only
//! The outline at the pointer while a new image waits for its place (#4430).

use crate::Workspace;
use oblikovati_api::types::Rgba;
use oblikovati_command_core::{
    SketchLineStyle, SketchOverlayPalette, SketchOverlaySampler, SketchRenderBatch,
    SketchRenderItem, SketchRenderPlane, SketchRenderPrimitive,
};
use oblikovati_storage::DocumentFiles;
use std::sync::Arc;

#[derive(Debug)]
struct ImageOutline {
    plane: SketchRenderPlane,
    path: Vec<[f64; 2]>,
}

impl ImageOutline {
    fn item(&self, color: &Rgba) -> SketchRenderItem {
        SketchRenderItem {
            entity_key: None,
            is_text: false,
            primitive: SketchRenderPrimitive::Paths2D {
                plane: self.plane,
                paths: vec![self.path.clone()],
                color: color.clone(),
                line_style: SketchLineStyle::Solid,
                width: 1.0,
                transient: true,
            },
        }
    }
}

impl SketchOverlaySampler for ImageOutline {
    fn sample(
        &self,
        _deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        Ok(SketchRenderBatch {
            items: vec![self.item(&palette.preview)],
            declines: Vec::new(),
        })
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// The rectangle of a picture of `size` with its upper left corner at `place`, in centimeters.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_command_core::SketchRenderPlane;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// fn show(ws: &Workspace<MemoryDocumentFiles>, on: SketchRenderPlane) {
    ///     let _ = ws.sketch_image_outline([2.0, 1.0], [0.0, 0.0], on);
    /// }
    /// ```
    pub fn sketch_image_outline(
        &self,
        [width, height]: [f64; 2],
        [x, y]: [f64; 2],
        plane: SketchRenderPlane,
    ) -> Arc<dyn SketchOverlaySampler> {
        let [right, low] = [x + width, y - height];
        let path = vec![[x, y], [right, y], [right, low], [x, low], [x, y]];
        Arc::new(ImageOutline { plane, path })
    }
}
