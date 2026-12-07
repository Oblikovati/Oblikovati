// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::{
    FeatureId,
    part::{PartFeatureDefinition, PartFeatureProgramError},
    sketch_emboss::SketchEmbossDefinition,
};

impl DocumentSnapshot {
    /// Append an Emboss to a private candidate. Example: `snapshot.create_sketch_emboss("Emboss1", definition, ids)?`.
    pub fn create_sketch_emboss(
        &mut self,
        name: &str,
        definition: SketchEmbossDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let id = ids.allocate_feature().map_err(HistoryError::Identity)?;
        let reads = definition
            .reads(&self.part_eval_snapshot())
            .map_err(|cause| {
                HistoryError::PartProgram(PartFeatureProgramError::Emboss { feature: id, cause })
            })?;
        let source = definition.sketch();
        self.append_sketch_feature(
            id,
            name,
            PartFeatureDefinition::SketchEmboss(Box::new(definition)),
            reads,
            source,
        )
    }
}
