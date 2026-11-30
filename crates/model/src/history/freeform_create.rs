// SPDX-License-Identifier: GPL-2.0-only
//! Create and edit Part Freeform features in part history (#3918).
use super::super::*;
use crate::feature::{FeatureId, freeform::FreeformDefinition, part::PartFeatureDefinition};

impl DocumentSnapshot {
    /// Append a Freeform feature (`Form1`, etc.); example: `snapshot.create_freeform("Form1", definition, ids)?`.
    pub fn create_freeform(
        &mut self,
        name: &str,
        definition: FreeformDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::Freeform(Box::new(definition)),
            reads,
            ids,
        )
    }

    /// Replace an existing Freeform feature definition in place; example: `snapshot.edit_freeform(id, definition)?`.
    pub fn edit_freeform(
        &mut self,
        feature: FeatureId,
        definition: FreeformDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        self.work_geometry
            .replace(
                feature,
                PartFeatureDefinition::Freeform(Box::new(definition)),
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
