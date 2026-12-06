// SPDX-License-Identifier: GPL-2.0-only
//! Wrapped cylindrical sketch package save/reopen roundtrip tests (#4187, #4189).
use crate::tests::harness::oblikovati_model::{
    document_sketch::{DocumentSketchId, DocumentSketches, WrappedCylinderPlacement},
    feature::{FeatureId, work_plane::WorkPlaneFaceReference},
    identity::{DocumentGuid, SemanticReferenceName},
    sketch::{Sketch2D, SketchEntityId},
};
use crate::tests::harness::oblikovati_persistence::package::DocumentPackage;

fn base_package() -> DocumentPackage {
    DocumentPackage::decode(
        b"schemaVersion: 2\ndocumentType: 1\ndisplayName: CylinderPart\nmodel:\n  parameters: []\n",
    )
    .unwrap()
}

#[test]
fn wrapped_cylinder_sketch_survives_package_save_and_reopen_with_exact_seam_and_face() {
    let guid: DocumentGuid = "00000000-0000-4000-8000-000000000055".parse().unwrap();
    let face_key = SemanticReferenceName::new(guid, FeatureId(1).0, 1, "prism", "side", &[1])
        .unwrap()
        .encode()
        .unwrap();
    let face = WorkPlaneFaceReference::new(face_key).unwrap();
    let wrapped = WrappedCylinderPlacement::new(face.clone(), -0.625).unwrap();

    let mut geometry = Sketch2D::default();
    geometry.add_point(SketchEntityId(1), [-1.5, 4.0]).unwrap();
    geometry.add_point(SketchEntityId(2), [1.5, 4.0]).unwrap();
    geometry.add_point(SketchEntityId(3), [1.5, 8.0]).unwrap();
    geometry.add_point(SketchEntityId(4), [-1.5, 8.0]).unwrap();
    geometry
        .add_line(SketchEntityId(5), [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    geometry
        .add_line(SketchEntityId(6), [SketchEntityId(2), SketchEntityId(3)])
        .unwrap();
    geometry
        .add_line(SketchEntityId(7), [SketchEntityId(3), SketchEntityId(4)])
        .unwrap();
    geometry
        .add_line(SketchEntityId(8), [SketchEntityId(4), SketchEntityId(1)])
        .unwrap();

    let mut sketches = DocumentSketches::default();
    sketches
        .add_on_wrapped_cylinder(DocumentSketchId(2), "Wrapped1", wrapped.clone(), geometry)
        .unwrap();

    let saved = base_package().with_sketches(&sketches, 2, 8).unwrap();
    let encoded = saved.encode().unwrap();
    let reopened = DocumentPackage::decode(&encoded).unwrap();
    let restored = reopened.restore_sketches().unwrap();
    assert!(sketches.same_recipe(&restored.sketches));
    let placed = restored.sketches.get(DocumentSketchId(2)).unwrap();
    assert_eq!(placed.wrapped_cylinder(), Some(&wrapped));
}
