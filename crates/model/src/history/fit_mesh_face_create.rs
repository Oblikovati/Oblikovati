// SPDX-License-Identifier: GPL-2.0-only
//! Create and edit Part Surface Fit Mesh Face features in part history (#3918).
use super::super::*;
use crate::feature::{
    FeatureId, fit_mesh_face::FitMeshFaceDefinition, part::PartFeatureDefinition,
};

impl DocumentSnapshot {
    /// Append Fit Mesh Face inputs; example: `snapshot.create_fit_mesh_face("Surface1", definition, ids)?`.
    pub fn create_fit_mesh_face(
        &mut self,
        name: &str,
        definition: FitMeshFaceDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::FitMeshFace(Box::new(definition)),
            reads,
            ids,
        )
    }

    /// Replace an existing Fit Mesh Face definition in place; example: `snapshot.edit_fit_mesh_face(id, definition)?`.
    pub fn edit_fit_mesh_face(
        &mut self,
        feature: FeatureId,
        definition: FitMeshFaceDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        self.work_geometry
            .replace(
                feature,
                PartFeatureDefinition::FitMeshFace(Box::new(definition)),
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
