// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::{
    AuthoredFeature, FeatureId,
    part::{PartFeatureDefinition, PartFeatureProgramError},
    sketch_sweep::SketchSweepDefinition,
};

impl DocumentSnapshot {
    /// Append the two Sweep sources to a private transaction candidate.
    /// Example: `snapshot.create_sketch_sweep("Sweep1", definition, ids)?`.
    pub fn create_sketch_sweep(
        &mut self,
        name: &str,
        definition: SketchSweepDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let id = ids.allocate_feature().map_err(HistoryError::Identity)?;
        let reads = definition
            .reads(&self.part_eval_snapshot())
            .map_err(|cause| {
                HistoryError::PartProgram(PartFeatureProgramError::Sweep {
                    feature: id,
                    cause: Box::new(cause),
                })
            })?;
        let sources = [
            definition.recipe().profile_sketch,
            definition.recipe().path_sketch,
        ];
        self.work_geometry
            .append(AuthoredFeature::new(
                id,
                name,
                PartFeatureDefinition::SketchSweep(Box::new(definition)),
                reads,
            ))
            .map_err(|cause| HistoryError::PartProgram(PartFeatureProgramError::Sequence(cause)))?;
        if let Some(states) = &mut self.model_states {
            states.register_feature(id.0);
        }
        for sketch in sources {
            if self.sketches.set_visible(sketch, false).is_err()
                && self.sketches.set_spatial_visible(sketch, false).is_err()
            {
                return Err(HistoryError::UnreservedSketchId(sketch.0));
            }
        }
        Ok(id)
    }
}
