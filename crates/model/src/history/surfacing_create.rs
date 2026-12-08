// SPDX-License-Identifier: GPL-2.0-only
//! Create first-class `Surfacing` feature records in part history (M49 Step 2, #4251, #4261).
use super::super::*;
use crate::feature::{
    FeatureId, part::PartFeatureDefinition, surfacing_feature::SurfacingFeatureDefinition,
};

impl DocumentSnapshot {
    /// Append a first-class `Surfacing` feature (`Skin1`, `Rail1`, `Square1`, `Revolve1`, `SurfacePrimitive1`, etc.).
    pub fn create_surfacing_feature(
        &mut self,
        name: &str,
        definition: SurfacingFeatureDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let definition = definition.with_bound_ids(&self.part_eval_snapshot());
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::Surfacing(Box::new(definition)),
            reads,
            ids,
        )
    }

    /// Replace an existing first-class `Surfacing` feature definition in part history.
    pub fn edit_surfacing_feature(
        &mut self,
        id: FeatureId,
        definition: SurfacingFeatureDefinition,
    ) -> Result<(), HistoryError> {
        let definition = definition.with_bound_ids(&self.part_eval_snapshot());
        let reads = definition.reads();
        self.replace_part_feature(
            id,
            PartFeatureDefinition::Surfacing(Box::new(definition)),
            reads,
        )
    }
}
