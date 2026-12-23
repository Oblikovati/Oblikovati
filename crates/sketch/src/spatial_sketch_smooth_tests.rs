// SPDX-License-Identifier: GPL-2.0-only
use super::super::SpatialSketchPoint;
use super::*;
use crate::document_sketch::DocumentSketchId;
use crate::spatial_sketch::{SpatialSketchControlVertexSpline, SpatialSketchLine};

#[test]
fn persists_and_validates_smooth_constraints_on_spatial_sketch() {
    let points = vec![
        SpatialSketchPoint {
            id: SketchEntityId(1),
            position: [-2.0, 0.0, 0.0],
        },
        SpatialSketchPoint {
            id: SketchEntityId(2),
            position: [0.0, 0.0, 0.0],
        },
        SpatialSketchPoint {
            id: SketchEntityId(3),
            position: [1.0, 0.5, 0.0],
        },
        SpatialSketchPoint {
            id: SketchEntityId(4),
            position: [2.0, 1.0, 0.0],
        },
    ];
    let lines = vec![SpatialSketchLine {
        id: SketchEntityId(10),
        endpoints: [SketchEntityId(1), SketchEntityId(2)],
        construction: false,
    }];
    let splines = vec![SpatialSketchControlVertexSpline {
        id: SketchEntityId(11),
        control_vertices: vec![SketchEntityId(2), SketchEntityId(3), SketchEntityId(4)],
        construction: false,
        polygon_visible: true,
        kind: Default::default(),
    }];
    let sketch = SpatialSketch::with_complete_spatial_geometry(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        points,
        lines,
        Vec::new(),
        splines,
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        true,
    )
    .expect("valid sketch");
    let updated = sketch
        .with_smooth_constraints(vec![SpatialSketchSmoothConstraint {
            id: SketchEntityId(20),
            spline: SketchEntityId(11),
            connected_curve: SketchEntityId(10),
            hidden: false,
        }])
        .expect("smooth constraint");
    assert_eq!(updated.smooth_constraints().len(), 1);
    let restored = SpatialSketch::from_recipe(&updated.recipe()).expect("round-trip");
    assert!(updated.same_recipe(&restored));
}
