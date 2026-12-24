// SPDX-License-Identifier: GPL-2.0-only
//! A new placed sketch, and its identity, name, and geometry.
use super::{DocumentSketchId, PlacedSketch, SketchDrafting, SketchLineStyle, SketchPlacement};
use crate::sketch::Sketch2D;

impl PlacedSketch {
    pub(super) fn new(
        id: DocumentSketchId,
        name: &str,
        placement: SketchPlacement,
        geometry: Sketch2D,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            visible: true,
            constraints_shown: false,
            degrees_of_freedom_shown: false,
            hidden_constraint_glyphs: Default::default(),
            line_style: SketchLineStyle::default(),
            placement,
            orientation: None,
            frame_edit: None,
            point_projections: Vec::new(),
            geometry_projections: Vec::new(),
            block_instances: Vec::new(),
            images: Vec::new(),
            drafting: SketchDrafting::default(),
            geometry,
            evaluation: None,
        }
    }
    /// Inspect the saved local sketch ID; example: `sketch.id()`.
    pub fn id(&self) -> DocumentSketchId {
        self.id
    }
    /// Inspect the authored name; example: `sketch.name()`.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Inspect the immutable geometry owner; example: `sketch.geometry().points()`.
    pub fn geometry(&self) -> &Sketch2D {
        &self.geometry
    }
    /// A copy with other geometry, for a preview that the document does not keep.
    pub(crate) fn with_geometry(&self, geometry: Sketch2D) -> Self {
        Self {
            geometry,
            ..self.clone()
        }
    }
}
