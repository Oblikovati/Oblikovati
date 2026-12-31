// SPDX-License-Identifier: GPL-2.0-only
//! Sketch reads that need the current work geometry of the part.

use super::{PartDocument, validation_err};
use crate::feature::FeatureId;
use oblikovati_api::wire::SketchEntityInfo;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;

impl PartDocument {
    /// The first feature behind the End of Part marker; new features read only what is before it.
    pub(crate) fn first_rolled_back(&self) -> Option<FeatureId> {
        let features = self.features();
        let marker = features.end_of_part()?;
        features.features().get(marker).map(|feature| feature.id())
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
}
