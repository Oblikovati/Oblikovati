// SPDX-License-Identifier: GPL-2.0-only
//! Sketches that stay at the top level of the browser although a feature uses them (#4430).

use super::{
    DocumentSketchId, DocumentSketchRecipe, DocumentSketches, SketchError, missing_sketch,
};

/// The first collection version that keeps the shared sketches.
pub(super) const SHARING_RECIPE_VERSION: u32 = 24;

impl DocumentSketches {
    /// Whether a 2D or 3D sketch is shared.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketchId, DocumentSketches};
    /// assert!(!DocumentSketches::default().is_shared(DocumentSketchId(7)));
    /// ```
    pub fn is_shared(&self, sketch: DocumentSketchId) -> bool {
        self.shared.contains(&sketch)
    }

    /// Share a 2D or 3D sketch, or stop it. The geometry and its solve stay.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketchId, DocumentSketches};
    /// let mut sketches = DocumentSketches::default();
    /// assert!(sketches.set_shared(DocumentSketchId(7), true).is_err());
    /// ```
    pub fn set_shared(
        &mut self,
        sketch: DocumentSketchId,
        shared: bool,
    ) -> Result<(), SketchError> {
        if !self.sketch_ids().contains(&sketch.0) {
            return Err(missing_sketch(sketch));
        }
        if shared {
            self.shared.insert(sketch);
        } else {
            self.shared.remove(&sketch);
        }
        Ok(())
    }

    pub(super) fn restore_shared(
        &mut self,
        recipe: &DocumentSketchRecipe,
    ) -> Result<(), SketchError> {
        if recipe.version < SHARING_RECIPE_VERSION && !recipe.shared.is_empty() {
            return Err(SketchError::Definition(format!(
                "shared sketches in recipe version {}: expected version {SHARING_RECIPE_VERSION}",
                recipe.version
            )));
        }
        let mut shared = recipe.shared.iter();
        shared.try_for_each(|sketch| self.set_shared(*sketch, true))
    }
}

#[cfg(test)]
#[path = "sharing_tests.rs"]
mod tests;
