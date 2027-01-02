// SPDX-License-Identifier: GPL-2.0-only
//! A sketch whose linked geometry did not follow its source is a failed sketch (#4405).
use super::{DocumentSketchId, DocumentSketches, PlacedSketch, SketchEvaluation};
use crate::sketch::SketchError;

impl PlacedSketch {
    /// True when both sketches have the same result of the last solve and of their sources.
    pub(super) fn same_evaluation(&self, other: &Self) -> bool {
        self.evaluation == other.evaluation && self.source_failures == other.source_failures
    }
}

impl DocumentSketches {
    /// Keep why the linked geometry of a sketch did not follow its source, or remove the cause
    /// when it did. Until then the sketch has the health of a failed solve, thus no feature uses
    /// the old geometry. Returns true when this changes the sketch.
    ///
    /// `linked` names the type of the geometry, because one type can follow when a different type
    /// in the same sketch does not.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::DocumentSketches;
    /// let mut sketches = DocumentSketches::default();
    /// let sketch = (DocumentSketchId(1), "cut edges");
    /// assert!(sketches.set_source_failure(sketch, None).is_err());
    /// ```
    pub fn set_source_failure(
        &mut self,
        (id, linked): (DocumentSketchId, &'static str),
        failure: Option<SketchError>,
    ) -> Result<bool, SketchError> {
        let index = self.index(id)?;
        let failure = failure.map(SketchEvaluation::Failed);
        let failures = &mut self.sketches[index].source_failures;
        let is_new = failures.get(linked) != failure.as_ref();
        match failure {
            Some(failure) => failures.insert(linked, failure),
            None => failures.remove(linked),
        };
        Ok(is_new)
    }
}

#[cfg(test)]
#[path = "source_failure_tests.rs"]
mod tests;
