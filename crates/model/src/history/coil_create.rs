// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::{
    FeatureId,
    part::{PartFeatureDefinition, PartFeatureProgramError},
    sketch_coil::SketchCoilDefinition,
};

impl DocumentSnapshot {
    /// Append a Coil to a private candidate. Example: `snapshot.create_sketch_coil("Coil1", definition, ids)?`.
    pub fn create_sketch_coil(
        &mut self,
        name: &str,
        definition: SketchCoilDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let id = ids.allocate_feature().map_err(HistoryError::Identity)?;
        let reads = definition
            .reads(&self.part_eval_snapshot())
            .map_err(|cause| {
                HistoryError::PartProgram(PartFeatureProgramError::Coil { feature: id, cause })
            })?;
        let source = definition.sketch();
        self.append_sketch_feature(
            id,
            name,
            PartFeatureDefinition::SketchCoil(Box::new(definition)),
            reads,
            source,
        )
    }
}
