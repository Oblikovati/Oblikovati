// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::shape_generator::{
    MassTargetMode, StudyConstraint, StudyConstraintKind, StudyLoad, StudyLoadKind,
};
use oblikovati_api::types::DOCUMENT_DRAWING;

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
