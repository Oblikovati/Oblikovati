// SPDX-License-Identifier: GPL-2.0-only
//! Sketch reads that need the current work geometry of the part.

use super::{PartDocument, validation_err};
use crate::feature::{
    FeatureId,
    work_geometry::{EvaluatedSketchFrames, reads_body_place},
};
use oblikovati_api::wire::SketchEntityInfo;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::{DocumentSketchId, SketchError};

impl PartDocument {
    /// The first feature behind the End of Part marker; new features read only what is before it.
    pub(crate) fn first_rolled_back(&self) -> Option<FeatureId> {
        let features = self.features();
        let marker = features.end_of_part()?;
        features.features().get(marker).map(|feature| feature.id())
    }

    /// True when a sketch has its place from a body, thus a reader needs an evaluation first.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(!part.has_sketch_on_body());
    /// ```
    pub fn has_sketch_on_body(&self) -> bool {
        self.sketches().sketches().iter().any(reads_body_place)
    }

    /// Take the body places from an evaluated copy of this document. The content stays the same.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = part.clone();
    /// part.take_sketch_frames(&evaluated);
    /// ```
    pub fn take_sketch_frames(&mut self, evaluated: &Self) {
        self.sketch_frames = evaluated.sketch_frames.clone();
    }

    /// Example: `document.keep_sketch_frames(evaluation.sketch_frames())`
    pub(crate) fn keep_sketch_frames(&mut self, frames: EvaluatedSketchFrames) {
        self.sketch_frames = frames;
    }

    /// List the entities of a sketch, with projected points at their current positions.
    ///
    /// # Example
    /// ```no_run
    /// fn count(part: &oblikovati_part::PartDocument, id: oblikovati_sketch::DocumentSketchId) -> usize {
    ///     part.sketch_entity_infos(id).map_or(0, |rows| rows.len())
    /// }
    /// ```
    pub fn sketch_entity_infos(
        &self,
        id: DocumentSketchId,
    ) -> Result<Vec<SketchEntityInfo>, DomainError> {
        let anchors = self.to_eval_snapshot().resolve_sketch_projected_points(id);
        let anchors = anchors.map_err(|cause| validation_err("sketch projected points", cause))?;
        let rows = self
            .sketches()
            .entity_infos(id, self.parameters(), &anchors, self.guid());
        rows.map_err(|cause| validation_err("sketch entities", cause))
    }

    /// Why the last solve of a sketch found no geometry for its sizes; nothing when it found one,
    /// or when the solve waits for the user.
    ///
    /// # Example
    /// ```no_run
    /// fn is_impossible(part: &oblikovati_part::PartDocument, id: oblikovati_sketch::DocumentSketchId) -> bool {
    ///     part.failed_sketch_solve(id).is_some()
    /// }
    /// ```
    #[must_use]
    pub fn failed_sketch_solve(&self, id: DocumentSketchId) -> Option<String> {
        let anchors = self.to_eval_snapshot().resolve_sketch_projected_points(id);
        let placed = self.sketches().get(id).ok()?;
        let failure = placed.solve_failure(self.parameters(), &anchors);
        failure.map(|failure| failure.to_string())
    }

    /// Keep why the linked geometry of a sketch did not follow the model, or remove the cause.
    /// The sketch then has the health of a failed sketch. Returns true when this is a change.
    pub(crate) fn set_sketch_source_failure(
        &mut self,
        link: (DocumentSketchId, &'static str),
        cause: Option<DomainError>,
    ) -> Result<bool, DomainError> {
        let failure = cause.map(|cause| SketchError::Definition(cause.to_string()));
        let is_new = self.sketches.set_source_failure(link, failure);
        let is_new = is_new.map_err(|cause| validation_err("linked geometry", cause))?;
        if is_new {
            self.bump_generation_derived();
        }
        Ok(is_new)
    }
}
