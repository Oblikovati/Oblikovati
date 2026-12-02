// SPDX-License-Identifier: GPL-2.0-only
//! Append and update Repair Bodies features on a Part candidate snapshot (#3918).
use super::super::*;
use crate::feature::{
    FeatureId, part::PartFeatureDefinition, repair_bodies::RepairBodiesDefinition,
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
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::RepairBodies(Box::new(definition)),
            reads,
            ids,
        )
    }

    /// Replace an existing Repair Bodies definition in place while preserving feature identity.
    /// Example: `snapshot.replace_repair_bodies(id, definition)?`.
    pub fn replace_repair_bodies(
        &mut self,
        feature: FeatureId,
        definition: RepairBodiesDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        self.replace_part_feature(
            feature,
            PartFeatureDefinition::RepairBodies(Box::new(definition)),
            reads,
        )
    }
}
