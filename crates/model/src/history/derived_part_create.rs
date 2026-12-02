// SPDX-License-Identifier: GPL-2.0-only
//! Append a Derived Part feature to a Part candidate snapshot.
use super::*;
use crate::feature::{FeatureId, derived_part::DerivedPartDefinition, part::PartFeatureDefinition};

impl DocumentSnapshot {
    /// Append a Derived Part feature to a private candidate.
    /// Example: `snapshot.create_derived_part("Part7.opd", definition, ids)?`.
    pub fn create_derived_part(
        &mut self,
        name: &str,
        definition: DerivedPartDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.source_reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::DerivedPart(Box::new(definition)),
            reads,
            ids,
        )
    }
}
