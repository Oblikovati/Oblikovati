// SPDX-License-Identifier: GPL-2.0-only

//! Visibility of the relation marks and the freedom marks of a sketch (#4308).

use super::PartDocument;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::{DocumentSketchId, SketchError};

impl PartDocument {
    /// Show the relation marks of a sketch, or hide them. Returns the new state.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn show(part: &mut oblikovati_part::PartDocument) {
    ///     assert!(part.toggle_sketch_constraint_marks(DocumentSketchId(1)).unwrap());
    /// }
    /// ```
    pub fn toggle_sketch_constraint_marks(
        &mut self,
        sketch: DocumentSketchId,
    ) -> Result<bool, DomainError> {
        let placed = self.sketches.get(sketch);
        let shown = !placed
            .map_err(SketchError::into_domain_error)?
            .constraints_shown();
        let done = self.sketches.set_constraints_shown(sketch, shown);
        done.map_err(SketchError::into_domain_error)?;
        Ok(shown)
    }

    /// Show the marks of the directions in which a sketch can still move, or hide them. Returns
    /// the new state.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn show(part: &mut oblikovati_part::PartDocument) {
    ///     assert!(part.toggle_sketch_freedom_marks(DocumentSketchId(1)).unwrap());
    /// }
    /// ```
    pub fn toggle_sketch_freedom_marks(
        &mut self,
        sketch: DocumentSketchId,
    ) -> Result<bool, DomainError> {
        let placed = self.sketches.get(sketch);
        let shown = !placed
            .map_err(SketchError::into_domain_error)?
            .degrees_of_freedom_shown();
        let done = self.sketches.set_degrees_of_freedom_shown(sketch, shown);
        done.map_err(SketchError::into_domain_error)?;
        Ok(shown)
    }
}
