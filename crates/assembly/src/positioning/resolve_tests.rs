// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use oblikovati_foundation::DocumentId;

fn on_assembly(entity: &str) -> ConstraintGeomRef {
    ConstraintGeomRef {
        occurrence: 0,
        entity: entity.into(),
    }
}

/// Each evaluation copies and solves all sketches of the assembly, and a solve reads two sides of
/// each relationship.
#[test]
fn all_sides_of_a_solve_use_one_evaluation_of_the_work_features() {
    let doc = AssemblyDocument::new(DocumentId::new(1).unwrap(), "Top");
    let components = ComponentSnapshotRegistry::default();
    let source = GeometrySource::new(&doc, &components);
    assert!(source.anchor(&on_assembly("XY Plane")).is_ok());
    assert!(source.own.get().is_none(), "an origin item needs no sketch");
    let refused = source.anchor(&on_assembly("plane/4")).unwrap_err();
    assert!(refused.to_string().contains("plane/4"), "{refused}");
    let first = std::ptr::from_ref(source.work_features().unwrap());
    let _ = source.anchor(&on_assembly("plane/5"));
    assert_eq!(first, std::ptr::from_ref(source.work_features().unwrap()));
}

#[test]
fn assembly_ucs_planes_resolve_from_work_features() {
    let mut doc = AssemblyDocument::new(DocumentId::new(1).unwrap(), "Top");
    let mut lent = doc.lend_part().unwrap();
    let mut eval = oblikovati_part::PartEvaluationService::new();
    let slice = oblikovati_part::PartFeatureSlice::new(oblikovati_part::PartFeatureKind::Ucs);
    slice
        .create_from_panel(&mut lent, &mut eval, &std::collections::BTreeMap::new())
        .unwrap();
    doc.take_back(&lent).unwrap();

    let rows = doc.ucs_feature_rows();
    assert_eq!(rows.len(), 1);
    let id = rows[0].0;
    assert_eq!(rows[0].1, "UCS1");
    let components = ComponentSnapshotRegistry::default();
    let source = GeometrySource::new(&doc, &components);
    for plane in ["xy", "yz", "xz"] {
        let anchor = source
            .anchor(&on_assembly(&format!("ucs/{}/{plane}", id.0)))
            .unwrap();
        assert_eq!(anchor.body, 0);
        assert_eq!(anchor.primitive.at, [0.0, 0.0, 0.0]);
    }
    assert!(
        source
            .anchor(&on_assembly(&format!("ucs/{}/bad", id.0)))
            .is_err()
    );
}
