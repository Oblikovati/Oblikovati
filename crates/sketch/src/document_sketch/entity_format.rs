// SPDX-License-Identifier: GPL-2.0-only
//! Edit presentation without invalidating geometric solve evidence.
use super::{DocumentSketchId, DocumentSketches, SketchError};
use crate::sketch::SketchEntityId;

impl DocumentSketches {
    /// Whether assigned per-entity sketch formatting is currently displayed (defaults to `true`).
    pub fn show_format(&self) -> bool {
        !self.hide_format_display
    }

    /// Show or hide the formats in the next picture. The switch belongs to the session of the
    /// document, which gives it to the copy that a picture uses (#4430); it is not an undo step.
    ///
    /// # Example
    /// ```
    /// let mut sketches = oblikovati_sketch::DocumentSketches::default();
    /// sketches.set_show_format(false);
    /// assert!(!sketches.show_format());
    /// ```
    pub fn set_show_format(&mut self, show: bool) {
        self.hide_format_display = !show;
    }

    /// Turn the points of `entities` into center points, or back when all of them are center
    /// points. Returns whether they are center points now. The solve stays.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketchId, DocumentSketches};
    /// let mut sketches = DocumentSketches::default();
    /// assert!(sketches.toggle_center_points(DocumentSketchId(9), &[]).is_err());
    /// ```
    pub fn toggle_center_points(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
    ) -> Result<bool, SketchError> {
        let index = self.index(sketch)?;
        let geometry = &mut self.sketches[index].geometry;
        let points = entities.iter().filter(|id| geometry.point(**id).is_ok());
        let points: Vec<_> = points.copied().collect();
        if points.is_empty() {
            return Err(SketchError::Definition(format!(
                "center point: expected selected points in an open sketch, got {entities:?}"
            )));
        }
        let center = !points.iter().all(|id| geometry.is_center_point(*id));
        for point in points {
            geometry.set_center_point(point, center)?;
        }
        Ok(center)
    }

    /// Set one member format while retaining the solve; example: `sketches.set_entity_format(sketch, line, format)?`.
    pub fn set_entity_format(
        &mut self,
        sketch: DocumentSketchId,
        entity: SketchEntityId,
        format: oblikovati_api::types::SketchEntityFormat,
    ) -> Result<(), SketchError> {
        let index = self.index(sketch)?;
        self.sketches[index]
            .geometry
            .set_entity_format(entity, format)
    }
}
