// SPDX-License-Identifier: GPL-2.0-only
use super::{AuthoredFeature, FeatureSequence, WorkGeometryDefinition, WorkGeometryError};
impl AuthoredFeature<WorkGeometryDefinition> {
    pub(crate) fn validate_plane_metadata(&self) -> Result<(), WorkGeometryError> {
        if self.construction_datum
            && matches!(
                self.definition(),
                WorkGeometryDefinition::SketchPrism(_)
                    | WorkGeometryDefinition::SketchSweep(_)
                    | WorkGeometryDefinition::SketchLoft(_)
                    | WorkGeometryDefinition::SketchRevolve(_)
                    | WorkGeometryDefinition::SketchCoil(_)
                    | WorkGeometryDefinition::SketchEmboss(_)
                    | WorkGeometryDefinition::SketchRib(_)
                    | WorkGeometryDefinition::SketchDecal(_)
                    | WorkGeometryDefinition::DerivedPart(_)
                    | WorkGeometryDefinition::ImportedModel(_)
                    | WorkGeometryDefinition::NonParametricBase(_)
                    | WorkGeometryDefinition::Surfacing(_)
                    | WorkGeometryDefinition::Unwrap(_)
                    | WorkGeometryDefinition::DeleteBody(_)
                    | WorkGeometryDefinition::Fillet(_)
                    | WorkGeometryDefinition::Chamfer(_)
                    | WorkGeometryDefinition::Hole(_)
                    | WorkGeometryDefinition::DeleteFace(_)
                    | WorkGeometryDefinition::ReplaceFace(_)
                    | WorkGeometryDefinition::Split(_)
                    | WorkGeometryDefinition::Sculpt(_)
                    | WorkGeometryDefinition::SurfaceTrim(_)
                    | WorkGeometryDefinition::Shell(_)
                    | WorkGeometryDefinition::MoveBody(_)
                    | WorkGeometryDefinition::Mirror(_)
                    | WorkGeometryDefinition::CircularPattern(_)
                    | WorkGeometryDefinition::RectangularPattern(_)
                    | WorkGeometryDefinition::SketchDrivenPattern(_)
            )
        {
            return Err(WorkGeometryError::Kind(super::WorkGeometryKindMismatch {
                feature: self.id(),
                expected: "construction datum",
                actual: "body feature",
            }));
        }
        self.validate_plane_orientation()?;
        self.validate_plane_display()
    }
}
impl FeatureSequence<WorkGeometryDefinition> {
    /// Reject plane-only metadata on other datum kinds; example: `datums.validate_plane_metadata()?` before adoption.
    pub fn validate_plane_metadata(&self) -> Result<(), WorkGeometryError> {
        for feature in self.features() {
            feature.validate_plane_metadata()?;
        }
        Ok(())
    }
}
