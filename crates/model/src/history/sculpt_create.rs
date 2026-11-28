// SPDX-License-Identifier: GPL-2.0-only
//! Append and edit Sculpt features on a `DocumentSnapshot` (#3918).
use super::super::{DocumentSnapshot, HistoryError, RecipeReservations};
use crate::feature::{FeatureId, part::PartFeatureDefinition, sculpt::SculptDefinition};

impl DocumentSnapshot {
    /// Append Sculpt inputs and mark consumed surface features hidden;
    /// example: `snapshot.create_sculpt("Sculpt1", definition, ids)?`.
    pub fn create_sculpt(
        &mut self,
        name: &str,
        definition: SculptDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.reads();
        let consumed_surfaces: Vec<FeatureId> = definition.surface_sources().to_vec();
        let id = self.create_body_feature(
            name,
            PartFeatureDefinition::Sculpt(Box::new(definition)),
            reads,
            ids,
        )?;
        for source in consumed_surfaces {
            let _ = self.work_geometry.set_datum_visible(source, false);
        }
        Ok(id)
    }

    /// Replace an existing Sculpt definition in place; example: `snapshot.edit_sculpt(id, definition)?`.
    pub fn edit_sculpt(
        &mut self,
        feature: FeatureId,
        definition: SculptDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        let consumed_surfaces: Vec<FeatureId> = definition.surface_sources().to_vec();
        self.work_geometry
            .replace(
                feature,
                PartFeatureDefinition::Sculpt(Box::new(definition)),
                reads,
            )
            .map_err(|cause| {
                HistoryError::PartProgram(crate::feature::part::PartFeatureProgramError::Sequence(
                    cause,
                ))
            })?;
        for source in consumed_surfaces {
            let _ = self.work_geometry.set_datum_visible(source, false);
        }
        Ok(())
    }
}
