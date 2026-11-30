// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::{
    FeatureId, circular_pattern::CircularPatternDefinition, mirror::MirrorDefinition,
    part::PartFeatureDefinition, rectangular_pattern::RectangularPatternDefinition,
    sketch_driven_pattern::SketchDrivenPatternDefinition,
};

impl DocumentSnapshot {
    /// Author a feature grid in a private document candidate.
    /// Example: `snapshot.create_rectangular_feature_pattern("Pattern1", definition, ids)?`.
    pub fn create_rectangular_feature_pattern(
        &mut self,
        name: &str,
        definition: RectangularPatternDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::RectangularPattern(Box::new(definition)),
            reads,
            ids,
        )
    }

    /// Replace an existing rectangular pattern feature definition in a private candidate.
    /// Example: `snapshot.edit_rectangular_feature_pattern(id, definition)?`.
    pub fn edit_rectangular_feature_pattern(
        &mut self,
        id: FeatureId,
        definition: RectangularPatternDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        self.work_geometry
            .replace(
                id,
                PartFeatureDefinition::RectangularPattern(Box::new(definition)),
                reads,
            )
            .map_err(|cause| {
                HistoryError::PartProgram(crate::feature::part::PartFeatureProgramError::Sequence(
                    cause,
                ))
            })
            .map(|_| ())
    }

    /// Author a circular pattern in a private candidate.
    /// Example: `snapshot.create_circular_feature_pattern("Pattern1", definition, ids)?`.
    pub fn create_circular_feature_pattern(
        &mut self,
        name: &str,
        definition: CircularPatternDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::CircularPattern(Box::new(definition)),
            reads,
            ids,
        )
    }

    /// Author a feature or solid mirror in a private candidate.
    /// Example: `snapshot.create_mirrored_features("Mirror1", definition, ids)?`.
    pub fn create_mirrored_features(
        &mut self,
        name: &str,
        definition: MirrorDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::Mirror(Box::new(definition)),
            reads,
            ids,
        )
    }

    /// Replace an existing Mirror feature definition in-place.
    pub fn replace_mirror(
        &mut self,
        feature: FeatureId,
        definition: MirrorDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        self.work_geometry
            .replace(
                feature,
                PartFeatureDefinition::Mirror(Box::new(definition)),
                reads,
            )
            .map_err(|cause| {
                HistoryError::PartProgram(crate::feature::part::PartFeatureProgramError::Sequence(
                    cause,
                ))
            })
            .map(|_| ())
    }

    /// Replace an existing Circular Pattern feature definition in-place.
    pub fn replace_circular_pattern(
        &mut self,
        feature: FeatureId,
        definition: CircularPatternDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        self.work_geometry
            .replace(
                feature,
                PartFeatureDefinition::CircularPattern(Box::new(definition)),
                reads,
            )
            .map_err(|cause| {
                HistoryError::PartProgram(crate::feature::part::PartFeatureProgramError::Sequence(
                    cause,
                ))
            })
            .map(|_| ())
    }

    /// Author a Sketch Driven Pattern in a private candidate.
    /// Example: `snapshot.create_sketch_driven_pattern("Sketch Driven Pattern1", definition, ids)?`.
    pub fn create_sketch_driven_pattern(
        &mut self,
        name: &str,
        definition: SketchDrivenPatternDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let reads = definition.reads();
        self.create_body_feature(
            name,
            PartFeatureDefinition::SketchDrivenPattern(Box::new(definition)),
            reads,
            ids,
        )
    }

    /// Replace an existing Sketch Driven Pattern feature definition in-place.
    pub fn replace_sketch_driven_pattern(
        &mut self,
        feature: FeatureId,
        definition: SketchDrivenPatternDefinition,
    ) -> Result<(), HistoryError> {
        let reads = definition.reads();
        self.work_geometry
            .replace(
                feature,
                PartFeatureDefinition::SketchDrivenPattern(Box::new(definition)),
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
