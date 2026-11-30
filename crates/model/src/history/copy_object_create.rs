// SPDX-License-Identifier: GPL-2.0-only
//! Create and edit Part Modify Copy Object features in part history (#3918).
use super::super::*;
use crate::feature::{FeatureId, copy_object::CopyObjectDefinition, part::PartFeatureDefinition};

impl DocumentSnapshot {
    /// Append Copy Object inputs; example: `snapshot.create_copy_object("Composite1", definition, ids)?`.
    pub fn create_copy_object(
        &mut self,
        name: &str,
        definition: CopyObjectDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::CopyObject(Box::new(definition)),
            reads,
            ids,
        )
    }

    /// Replace an existing Copy Object definition in place; example: `snapshot.edit_copy_object(id, definition)?`.
    pub fn edit_copy_object(
        &mut self,
        feature: FeatureId,
        definition: CopyObjectDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        self.work_geometry
            .replace(
                feature,
                PartFeatureDefinition::CopyObject(Box::new(definition)),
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
