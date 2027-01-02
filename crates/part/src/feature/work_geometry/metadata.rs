// SPDX-License-Identifier: GPL-2.0-only
use super::{AuthoredFeature, FeatureSequence, WorkGeometryDefinition, WorkGeometryError};
fn is_body_feature_part1(def: &WorkGeometryDefinition) -> bool {
    matches!(
        def,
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
    )
}

fn is_body_feature_part2(def: &WorkGeometryDefinition) -> bool {
    matches!(
        def,
        WorkGeometryDefinition::Fillet(_)
            | WorkGeometryDefinition::Chamfer(_)
            | WorkGeometryDefinition::Hole(_)
            | WorkGeometryDefinition::DeleteFace(_)
            | WorkGeometryDefinition::ReplaceFace(_)
            | WorkGeometryDefinition::Split(_)
            | WorkGeometryDefinition::Sculpt(_)
            | WorkGeometryDefinition::SurfaceTrim(_)
            | WorkGeometryDefinition::Shell(_)
            | WorkGeometryDefinition::MoveBody(_)
            | WorkGeometryDefinition::ZeroTransforms(_)
            | WorkGeometryDefinition::Mirror(_)
            | WorkGeometryDefinition::CircularPattern(_)
            | WorkGeometryDefinition::RectangularPattern(_)
            | WorkGeometryDefinition::SketchDrivenPattern(_)
    )
}

impl AuthoredFeature<WorkGeometryDefinition> {
    pub(crate) fn validate_plane_metadata(&self) -> Result<(), WorkGeometryError> {
        let def = self.definition();
        if self.construction_datum && (is_body_feature_part1(def) || is_body_feature_part2(def)) {
            return Err(WorkGeometryError::Kind(super::WorkGeometryKindMismatch {
                feature: self.id(),
                expected: "construction datum",
                actual: "body feature",
            }));
        }
        self.validate_shown_name()?;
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
