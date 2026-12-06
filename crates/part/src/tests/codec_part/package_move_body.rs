// SPDX-License-Identifier: GPL-2.0-only
//! Native YAML preserves ordered body-motion drivers (#4097).
use crate::tests::harness::oblikovati_model::{
    feature::{
        AuthoredFeature, FeatureId, FeatureSequence,
        move_body::{MoveBodyDefinition, MoveBodyOperation},
        part::PartFeatureDefinition,
        work_geometry::{DatumAngle, DatumLength},
    },
    identity::{DocumentGuid, SemanticReferenceName},
    sketch::SketchPlane,
};
use crate::tests::harness::oblikovati_persistence::package::DocumentPackage;
fn program() -> FeatureSequence<PartFeatureDefinition> {
    let mut program = FeatureSequence::default();
    program
        .append(AuthoredFeature::datum(
            FeatureId(1),
            "Source",
            PartFeatureDefinition::Fixed(SketchPlane::xy()),
        ))
        .unwrap();
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let body = SemanticReferenceName::new(doc, 1, 4, "fixture", "source", &[1])
        .unwrap()
        .encode()
        .unwrap();
    let motion = MoveBodyDefinition::new(
        body,
        vec![
            MoveBodyOperation::Translation([
                DatumLength::Constant(-0.),
                DatumLength::Parameter(3),
                DatumLength::Constant(2.),
            ]),
            MoveBodyOperation::AlongRay {
                direction: [0., 3., 4.],
                distance: DatumLength::Parameter(3),
            },
            MoveBodyOperation::Rotation {
                origin: [DatumLength::Constant(0.); 3],
                direction: [0., 0., 1.],
                angle: DatumAngle::parameter(4),
            },
        ],
    )
    .unwrap();
    let reads = motion.reads();
    program
        .append(AuthoredFeature::new(
            FeatureId(2),
            "Move",
            PartFeatureDefinition::MoveBody(Box::new(motion)),
            reads,
        ))
        .unwrap();
    program
}
#[test]
fn motion_program_preserves_order_and_scalar_sources_through_native_yaml() {
    let source = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\n").unwrap();
    let original = program();
    let encoded = source
        .with_work_geometry(&original, 2)
        .unwrap()
        .encode()
        .unwrap();
    let reopened = DocumentPackage::decode(&encoded).unwrap();
    let restored = reopened.restore_work_geometry().unwrap();
    assert!(original.same_work_geometry_recipe(&restored.program));
    assert_eq!(reopened.encode().unwrap(), encoded);
}

#[test]
fn v2_motion_metadata_persists_at_program_version_83_and_source_version_73() {
    use crate::tests::harness::oblikovati_model::feature::move_body::MoveBodyOperationMeta;
    let mut program = FeatureSequence::default();
    program
        .append(AuthoredFeature::datum(
            FeatureId(1),
            "Source",
            PartFeatureDefinition::Fixed(SketchPlane::xy()),
        ))
        .unwrap();
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let body = SemanticReferenceName::new(doc, 1, 4, "fixture", "source", &[1])
        .unwrap()
        .encode()
        .unwrap();
    let motion = MoveBodyDefinition::new_with_metadata(
        body,
        vec![MoveBodyOperation::AlongRay {
            direction: [-1., 0., 0.],
            distance: DatumLength::Constant(1.),
        }],
        vec![MoveBodyOperationMeta {
            axis_label: Some("X Axis".into()),
            reversed: true,
        }],
    )
    .unwrap();
    let reads = motion.reads();
    program
        .append(AuthoredFeature::new(
            FeatureId(2),
            "Move1",
            PartFeatureDefinition::MoveBody(Box::new(motion)),
            reads,
        ))
        .unwrap();
    let source = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\n").unwrap();
    let encoded = source
        .with_work_geometry(&program, 2)
        .unwrap()
        .encode()
        .unwrap();
    let text = String::from_utf8(encoded.clone()).unwrap();
    assert!(
        text.contains("version: 83"),
        "expected program version 83:\n{text}"
    );
    assert!(
        text.contains("version: 73"),
        "expected source version 73:\n{text}"
    );
    let reopened = DocumentPackage::decode(&encoded).unwrap();
    let restored = reopened.restore_work_geometry().unwrap();
    assert!(program.same_work_geometry_recipe(&restored.program));
    assert_eq!(reopened.encode().unwrap(), encoded);
}
