// SPDX-License-Identifier: GPL-2.0-only
//! Create `NonParametricBaseFeature` records in part history (ADR-0044, #4246).
use super::super::*;
use crate::feature::{
    FeatureId, non_parametric_base::NonParametricBaseDefinition, part::PartFeatureDefinition,
};

impl DocumentSnapshot {
    /// Append a `NonParametricBaseFeature` (`Base1`, etc.); example: `snapshot.create_non_parametric_base("Base1", definition, ids)?`.
    pub fn create_non_parametric_base(
        &mut self,
        name: &str,
        definition: NonParametricBaseDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::NonParametricBase(Box::new(definition)),
            reads,
            ids,
        )
    }
}
