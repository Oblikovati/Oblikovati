// SPDX-License-Identifier: GPL-2.0-only
//! Append and update Repair Bodies features on a Part candidate snapshot (#3918).
use super::super::*;
use crate::feature::{
    AuthoredFeature, FeatureId,
    part::{PartFeatureDefinition, PartFeatureProgramError},
    repair_bodies::RepairBodiesDefinition,
};

impl DocumentSnapshot {
    /// Append a Repair Bodies feature (`Repaired Geometry1`) to a private candidate.
    /// Example: `snapshot.create_repair_bodies("Repaired Geometry1", definition, ids)?`.
    pub fn create_repair_bodies(
        &mut self,
        name: &str,
        definition: RepairBodiesDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let id = ids.allocate_feature().map_err(HistoryError::Identity)?;
        let reads = definition.reads();
        self.work_geometry
            .append(AuthoredFeature::new(
                id,
                name,
                PartFeatureDefinition::RepairBodies(Box::new(definition)),
                reads,
            ))
            .map_err(|cause| HistoryError::PartProgram(PartFeatureProgramError::Sequence(cause)))?;
        if let Some(states) = &mut self.model_states {
            states.register_feature(id.0);
        }
        Ok(id)
    }

    /// Replace an existing Repair Bodies definition in place while preserving feature identity.
    /// Example: `snapshot.replace_repair_bodies(id, definition)?`.
    pub fn replace_repair_bodies(
        &mut self,
        feature: FeatureId,
        definition: RepairBodiesDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        self.work_geometry
            .replace(
                feature,
                PartFeatureDefinition::RepairBodies(Box::new(definition)),
                reads,
            )
            .map(|_| ())
            .map_err(|cause| HistoryError::PartProgram(PartFeatureProgramError::Sequence(cause)))
    }
}
