// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::document_sketch::DocumentSketchId;
use crate::spatial_sketch::{SpatialSketchControlVertexSpline, SpatialSketchLine};

#[test]
fn aligns_spline_control_vertices_for_zero_curvature_line_g2() {
    let positions = [
        [0.0, 0.0, 0.0],
        [1.0, 0.6, 0.2],
        [2.0, 1.5, 0.8],
        [3.0, 1.0, 0.0],
    ];
    let aligned = align_spline_cv_smooth_g2(&positions, false, [1.0, 0.0, 0.0], [0.0, 0.0, 0.0])
        .expect("g2 alignment");
    assert!(aligned[1][1].abs() < 1e-9 && aligned[1][2].abs() < 1e-9);
    assert!(aligned[2][1].abs() < 1e-9 && aligned[2][2].abs() < 1e-9);
    assert!(aligned[1][0] > 0.0 && aligned[2][0] > aligned[1][0]);
}

#[test]
fn aligns_spline_control_vertices_for_nonzero_arc_curvature_g2() {
    let positions = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
    ];
    // Radius 2.0 arc curving toward +Y -> curvature = [0, 0.5, 0].
    let aligned = align_spline_cv_smooth_g2(&positions, false, [1.0, 0.0, 0.0], [0.0, 0.5, 0.0])
        .expect("g2 arc alignment");
    // For cubic Bezier (n=4, interior=0, h1=1, h2=1), ratio = 3/2 = 1.5, d1 = 1 -> y2 = 0.75.
    assert!((aligned[2][1] - 0.75).abs() < 1e-9);
    assert!(aligned[1][1].abs() < 1e-9);
}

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
