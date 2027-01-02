// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for handle-aware 3D spatial spline evaluation (#4426, #4431).

use super::super::{SpatialAxis, SpatialSketchPoint};
use super::handle_eval::normalize_vec;
use super::*;
use crate::DocumentSketchId;

fn test_sketch_with_spline(kind: SpatialSplineKind, tangent: [f64; 3]) -> SpatialSketch {
    let points = vec![
        SpatialSketchPoint {
            id: SketchEntityId(1),
            position: [0.0, 0.0, 0.0],
        },
        SpatialSketchPoint {
            id: SketchEntityId(2),
            position: [5.0, 4.0, 0.0],
        },
        SpatialSketchPoint {
            id: SketchEntityId(3),
            position: [10.0, 0.0, 0.0],
        },
    ];
    let mut recipe = SpatialSketch::new(DocumentSketchId(1), None, points, Vec::new())
        .unwrap()
        .recipe();
    recipe.splines = vec![SpatialSketchControlVertexSpline {
        id: SketchEntityId(10),
        control_vertices: vec![SketchEntityId(1), SketchEntityId(2), SketchEntityId(3)],
        construction: false,
        polygon_visible: true,
        kind,
    }];
    recipe.spline_handles = vec![SpatialSplineHandle {
        id: SketchEntityId(20),
        spline: SketchEntityId(10),
        fit_point_index: 0,
        tangent,
        weight: 1.0,
    }];
    SpatialSketch::from_recipe(&recipe).expect("valid spatial sketch")
}

#[test]
fn aligning_handle_to_axis_changes_interpolation_spline_samples_and_start_tangent() {
    let sketch = test_sketch_with_spline(SpatialSplineKind::Interpolation, [0.2, 0.98, 0.0]);
    let spline = sketch.spline(SketchEntityId(10)).unwrap();
    let before = sketch.sample_spline_points(spline, 32).unwrap();

    let mut handles = sketch.spline_handles().to_vec();
    let err = align_handles_to_axis(&mut handles, SketchEntityId(10), SpatialAxis::X);
    assert!(err > 0.5);
    let positions = sketch.spline_control_positions(spline).unwrap();
    let after = spline.sample_points_with_handles(&positions, &handles, 32);

    assert_ne!(before, after, "aligned handle must alter evaluated samples");
    let dt = [
        after[1][0] - after[0][0],
        after[1][1] - after[0][1],
        after[1][2] - after[0][2],
    ];
    let unit_dt = normalize_vec(dt).unwrap();
    assert!(
        unit_dt[0].abs() > 0.95 && unit_dt[1].abs() < 0.25,
        "start tangent should align toward X axis after handle alignment, got {unit_dt:?}"
    );
}

#[test]
fn aligning_handle_to_axis_changes_control_vertex_spline_samples_and_start_tangent() {
    let sketch = test_sketch_with_spline(SpatialSplineKind::ControlVertex, [0.2, 0.98, 0.0]);
    let spline = sketch.spline(SketchEntityId(10)).unwrap();
    let before = sketch.sample_spline_points(spline, 32).unwrap();

    let mut handles = sketch.spline_handles().to_vec();
    let err = align_handles_to_axis(&mut handles, SketchEntityId(10), SpatialAxis::X);
    assert!(err > 0.5);
    let positions = sketch.spline_control_positions(spline).unwrap();
    let after = spline.sample_points_with_handles(&positions, &handles, 32);

    assert_ne!(before, after, "aligned handle must alter B-spline samples");
    let dt = [
        after[1][0] - after[0][0],
        after[1][1] - after[0][1],
        after[1][2] - after[0][2],
    ];
    let unit_dt = normalize_vec(dt).unwrap();
    assert!(
        unit_dt[0].abs() > 0.95 && unit_dt[1].abs() < 0.25,
        "B-spline start tangent should align toward X axis, got {unit_dt:?}"
    );
}
