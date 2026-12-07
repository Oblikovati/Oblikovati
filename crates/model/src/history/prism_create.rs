// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::{
    AuthoredFeature, FeatureId, part::PartFeatureProgramError, sketch_prism::SketchPrismDefinition,
};
impl DocumentEditHistory {
    /// Add authored prism inputs to the common feature owner and transaction.
    /// Example: `history.create_sketch_prism(&token, "Extrude", definition)?` before commit.
    pub fn create_sketch_prism(
        &mut self,
        token: &TransactionToken,
        name: &str,
        definition: SketchPrismDefinition,
    ) -> Result<FeatureId, EditError<HistoryError>> {
        self.edit(token, |snapshot, ids| {
            snapshot.create_sketch_prism(name, definition, ids)
        })
    }
}

impl DocumentSnapshot {
    /// Prepare extrusion inputs inside the shared session command candidate.
    /// Example: `snapshot.create_sketch_prism("Extrude", definition, ids)?`.
    pub fn create_sketch_prism(
        &mut self,
        name: &str,
        definition: SketchPrismDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let id = ids.allocate_feature().map_err(HistoryError::Identity)?;
        let sketch = definition.sketch();
        let feature =
            AuthoredFeature::sketch_prism(id, name, definition, &self.part_eval_snapshot())
                .map_err(|cause| {
                    HistoryError::PartProgram(PartFeatureProgramError::Prism { feature: id, cause })
                })?;
        self.work_geometry
            .append(feature)
            .map_err(|cause| HistoryError::PartProgram(PartFeatureProgramError::Sequence(cause)))?;
        if let Some(states) = &mut self.model_states {
            states.register_feature(id.0);
        }
        // The solid now stands for the profile; its browser row calls the sketch back.
        self.sketches
            .set_visible(sketch, false)
            .map_err(|_| HistoryError::UnreservedSketchId(sketch.0))?;
        Ok(id)
    }
}
