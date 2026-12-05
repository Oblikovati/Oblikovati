// SPDX-License-Identifier: GPL-2.0-only
//! Optional top-level `shapeGenerator` document package section (#3918).
use super::*;
use oblikovati_api::types::DOCUMENT_PART;
use oblikovati_model::shape_generator::ShapeGeneratorStudy;

const SECTION: &str = "shapeGenerator";

impl DocumentPackage {
    /// Restore an optional Shape Generator study from a part document package.
    /// Example: `let study = package.restore_shape_generator()?;`
    pub fn restore_shape_generator(
        &self,
    ) -> Result<Option<ShapeGeneratorStudy>, PackageCodecError> {
        let Some(section) = self.root().get(SECTION) else {
            return Ok(None);
        };
        if self.manifest().document_type != DOCUMENT_PART.0 {
            return Err(PackageCodecError(format!(
                "document type {} with {SECTION}: expected a part document",
                self.manifest().document_type
            )));
        }
        if section.is_null() {
            return Ok(None);
        }
        let study: ShapeGeneratorStudy =
            serde_yaml_ng::from_value(section.clone()).map_err(|cause| {
                PackageCodecError(format!(
                    "{SECTION} {section:?}: expected a shape generator study mapping: {cause}"
                ))
            })?;
        study.validate().map_err(PackageCodecError)?;
        Ok(Some(study))
    }

    /// Store or remove the optional Shape Generator study on a part document package.
    /// Example: `let stored = package.with_shape_generator(Some(&study))?;`
    pub fn with_shape_generator(
        &self,
        study: Option<&ShapeGeneratorStudy>,
    ) -> Result<Self, PackageCodecError> {
        let Some(study) = study else {
            let mut candidate = self.clone();
            candidate.root_mut().remove(SECTION);
            return Ok(candidate);
        };
        if self.manifest().document_type != DOCUMENT_PART.0 {
            return Err(PackageCodecError(format!(
                "document type {} with {SECTION}: expected a part document",
                self.manifest().document_type
            )));
        }
        study.validate().map_err(PackageCodecError)?;
        let encoded = serde_yaml_ng::to_value(study).map_err(|cause| {
            PackageCodecError(format!(
                "{SECTION} {study:?}: expected serializable study: {cause}"
            ))
        })?;
        let mut candidate = self.clone();
        candidate.root_mut().insert(SECTION.into(), encoded);
        Ok(candidate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::DOCUMENT_DRAWING;
    use oblikovati_model::shape_generator::{
        MassTargetMode, StudyConstraint, StudyConstraintKind, StudyLoad, StudyLoadKind,
    };

    #[test]
    fn round_trips_shape_generator_study_in_part_package() {
        let package = DocumentPackage::empty(DOCUMENT_PART, "Bracket");
        assert_eq!(package.restore_shape_generator().unwrap(), None);

        let mut study = ShapeGeneratorStudy::default();
        study.settings.target_mode = MassTargetMode::TargetMass;
        study.settings.target_mass_kg = 0.085;
        study.constraints.push(StudyConstraint {
            id: 1,
            name: "Fixed Constraint:1".into(),
            kind: StudyConstraintKind::Fixed {
                face_ref: "face-top".into(),
                face_center: [0.0, 0.0, 2.0],
                face_normal: [0.0, 0.0, 1.0],
            },
        });
        study.loads.push(StudyLoad {
            id: 2,
            name: "Force:1".into(),
            kind: StudyLoadKind::Force {
                face_ref: "face-bottom".into(),
                face_center: [0.0, 0.0, 0.0],
                face_normal: [0.0, 0.0, -1.0],
                magnitude_n: 100.0,
                use_vector_components: false,
                components_n: [0.0, 0.0, 100.0],
                display_glyph: true,
                glyph_scale: 1.0,
            },
        });

        let stored = package.with_shape_generator(Some(&study)).unwrap();
        let encoded = stored.encode().unwrap();
        let decoded = DocumentPackage::decode(&encoded).unwrap();
        assert_eq!(decoded.restore_shape_generator().unwrap(), Some(study));

        let cleared = decoded.with_shape_generator(None).unwrap();
        assert_eq!(cleared.restore_shape_generator().unwrap(), None);
    }

    #[test]
    fn rejects_shape_generator_section_on_non_part_document() {
        let drawing = DocumentPackage::empty(DOCUMENT_DRAWING, "Drawing");
        assert!(
            drawing
                .with_shape_generator(Some(&ShapeGeneratorStudy::default()))
                .is_err()
        );
    }
}
