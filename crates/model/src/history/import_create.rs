// SPDX-License-Identifier: GPL-2.0-only
//! Append an Imported Model feature to a Part candidate snapshot.
#[path = "repair_bodies_create.rs"]
mod repair_bodies_create;
#[path = "unwrap_create.rs"]
mod unwrap_create;
use super::*;
use crate::feature::{
    FeatureId, imported_model::ImportedModelDefinition, part::PartFeatureDefinition,
};

impl DocumentSnapshot {
    /// Append an Imported Model feature to a private candidate.
    /// Example: `snapshot.create_imported_model("Solid1:1", definition, ids)?`.
    pub fn create_imported_model(
        &mut self,
        name: &str,
        definition: ImportedModelDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.source_reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::ImportedModel(Box::new(definition)),
            reads,
            ids,
        )
    }
}
