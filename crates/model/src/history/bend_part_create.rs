// SPDX-License-Identifier: GPL-2.0-only
//! Create and edit Part Modify Bend Part features in part history (#3918).
use super::super::*;
use crate::feature::{FeatureId, bend_part::BendPartDefinition, part::PartFeatureDefinition};

impl DocumentSnapshot {
    /// Append Bend Part inputs; example: `snapshot.create_bend_part("Bend Part1", definition, ids)?`.
    pub fn create_bend_part(
        &mut self,
        name: &str,
        definition: BendPartDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::BendPart(Box::new(definition)),
            reads,
            ids,
        )
    }

    /// Replace an existing Bend Part definition in place; example: `snapshot.edit_bend_part(id, definition)?`.
    pub fn edit_bend_part(
        &mut self,
        feature: FeatureId,
        definition: BendPartDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        self.work_geometry
            .replace(
                feature,
                PartFeatureDefinition::BendPart(Box::new(definition)),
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
