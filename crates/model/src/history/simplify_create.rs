// SPDX-License-Identifier: GPL-2.0-only
//! Create and edit Part Simplify features in part history (#3918).
use super::super::*;
use crate::feature::{FeatureId, part::PartFeatureDefinition, simplify::SimplifyDefinition};

impl DocumentSnapshot {
    /// Append Simplify inputs; example: `snapshot.create_simplify("Simplify1", definition, ids)?`.
    pub fn create_simplify(
        &mut self,
        name: &str,
        definition: SimplifyDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::Simplify(Box::new(definition)),
            reads,
            ids,
        )
    }

    /// Replace an existing Simplify definition in place; example: `snapshot.edit_simplify(id, definition)?`.
    pub fn edit_simplify(
        &mut self,
        feature: FeatureId,
        definition: SimplifyDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        self.work_geometry
            .replace(
                feature,
                PartFeatureDefinition::Simplify(Box::new(definition)),
                reads,
            )
            .map_err(|cause| {
                HistoryError::PartProgram(crate::feature::part::PartFeatureProgramError::Sequence(
                    cause,
                ))
            })
            .map(|_| ())
    }
}
