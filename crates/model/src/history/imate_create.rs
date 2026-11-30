// SPDX-License-Identifier: GPL-2.0-only
//! Create and edit Part Author iMate features in part history (#3918).
use super::super::*;
use crate::feature::{FeatureId, imate::IMateDefinition, part::PartFeatureDefinition};

impl DocumentSnapshot {
    /// Append iMate inputs; example: `snapshot.create_imate("iMate:1", definition, ids)?`.
    pub fn create_imate(
        &mut self,
        name: &str,
        definition: IMateDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::IMate(Box::new(definition)),
            reads,
            ids,
        )
    }

    /// Replace an existing iMate definition in place; example: `snapshot.edit_imate(id, definition)?`.
    pub fn edit_imate(
        &mut self,
        feature: FeatureId,
        definition: IMateDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        self.work_geometry
            .replace(
                feature,
                PartFeatureDefinition::IMate(Box::new(definition)),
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
