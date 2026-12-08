// SPDX-License-Identifier: GPL-2.0-only
//! Append a Rib feature to a Part candidate snapshot.
use super::*;
use crate::feature::{
    FeatureId,
    part::{PartFeatureDefinition, PartFeatureProgramError},
    sketch_rib::SketchRibDefinition,
};

impl DocumentSnapshot {
    /// Append a Rib feature to a private candidate.
    /// Example: `snapshot.create_sketch_rib("Rib1", definition, ids)?`.
    pub fn create_sketch_rib(
        &mut self,
        name: &str,
        definition: SketchRibDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let id = ids.allocate_feature().map_err(HistoryError::Identity)?;
        let reads = definition
            .reads(&self.part_eval_snapshot())
            .map_err(|cause| {
                HistoryError::PartProgram(PartFeatureProgramError::Rib { feature: id, cause })
            })?;
        let source = definition.sketch();
        self.append_sketch_feature(
            id,
            name,
            PartFeatureDefinition::SketchRib(Box::new(definition)),
            reads,
            source,
        )
    }
}
