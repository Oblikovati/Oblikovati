// SPDX-License-Identifier: GPL-2.0-only
//! Append an Unwrap feature to a Part candidate snapshot.
use super::super::*;
use crate::feature::{FeatureId, part::PartFeatureDefinition, unwrap::UnwrapDefinition};

impl DocumentSnapshot {
    /// Append an Unwrap feature to a private candidate.
    /// Example: `snapshot.create_unwrap("Unwrap1", definition, ids)?`.
    pub fn create_unwrap(
        &mut self,
        name: &str,
        definition: UnwrapDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.source_reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::Unwrap(Box::new(definition)),
            reads,
            ids,
        )
    }
}
