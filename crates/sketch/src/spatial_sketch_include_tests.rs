// SPDX-License-Identifier: GPL-2.0-only
use super::super::SpatialSketchPoint;
use super::*;
use crate::document_sketch::DocumentSketchId;

#[test]
fn validates_and_round_trips_included_curve_recipe() {
    let p1 = SpatialSketchPoint {
        id: SketchEntityId(1),
        position: [0.0, 0.0, 2.0],
    };
    let p2 = SpatialSketchPoint {
        id: SketchEntityId(2),
        position: [-4.0, 0.0, 2.0],
    };
    let curve = SpatialSketchIncludedCurve {
        id: SketchEntityId(3),
        endpoints: [p1.id, p2.id],
        samples: vec![p1.position, p2.position],
        source_edge_key: vec![1, 2, 3],
        link_broken: false,
        construction: false,
    };
    let sketch = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch3".into()),
        vec![p1, p2],
        Vec::new(),
    )
    .expect("create spatial sketch")
    .with_included_curves(vec![curve.clone()])
    .expect("attach included curve");
    assert_eq!(sketch.included_curves(), std::slice::from_ref(&curve));
    let recipe = sketch.recipe();
    let restored = SpatialSketch::from_recipe(&recipe).expect("restore recipe");
    assert!(sketch.same_recipe(&restored));
    assert_eq!(restored.included_curves(), &[curve]);
}

#[test]
fn rejects_included_curve_with_identical_endpoints() {
    let p1 = SpatialSketchPoint {
        id: SketchEntityId(1),
        position: [0.0, 0.0, 2.0],
    };
    let bad = SpatialSketchIncludedCurve {
        id: SketchEntityId(2),
        endpoints: [p1.id, p1.id],
        samples: Vec::new(),
        source_edge_key: Vec::new(),
        link_broken: false,
        construction: false,
    };
    let err = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch3".into()),
        vec![p1],
        Vec::new(),
    )
    .expect("create spatial sketch")
    .with_included_curves(vec![bad])
    .expect_err("expected identical endpoint rejection");
    assert!(err.contains("distinct endpoint identities"));
}
