// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    document_sketch::DocumentSketchId,
    spatial_sketch::{SpatialSketchLine, SpatialSketchPoint},
};

#[test]
fn oriented_frame_to_world_y_is_orthonormal_and_distinct_from_world() {
    let frame = SpatialTransformFrame::oriented_to_axis([1.0, 2.0, 3.0], [0.0, 1.0, 0.0])
        .expect("valid Y axis");
    assert_eq!(frame.origin, [1.0, 2.0, 3.0]);
    assert!((frame.axes[0][1] - 1.0).abs() < 1e-9);
    assert!(dot3(frame.axes[0], frame.axes[1]).abs() < 1e-9);
    assert!(dot3(frame.axes[1], frame.axes[2]).abs() < 1e-9);
    assert!(dot3(frame.axes[0], frame.axes[2]).abs() < 1e-9);
    assert_ne!(
        frame.axes,
        SpatialTransformFrame::world([1.0, 2.0, 3.0]).axes
    );
}

#[test]
fn transform_entities_translates_and_rotates_selected_line_only() {
    let p1 = SketchEntityId(1);
    let p2 = SketchEntityId(2);
    let p3 = SketchEntityId(3);
    let l1 = SketchEntityId(10);
    let sketch = SpatialSketch::with_all_geometry(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        vec![
            SpatialSketchPoint {
                id: p1,
                position: [-2.0, 0.0, 0.0],
            },
            SpatialSketchPoint {
                id: p2,
                position: [0.0, 0.0, 0.0],
            },
            SpatialSketchPoint {
                id: p3,
                position: [2.0, 0.0, 1.0],
            },
        ],
        vec![SpatialSketchLine {
            id: l1,
            endpoints: [p1, p2],
            construction: false,
        }],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        true,
    )
    .expect("valid spatial sketch");

    let spec = SpatialTransformSpec {
        frame: SpatialTransformFrame::world([0.0, 0.0, 0.0]),
        translation_local: [1.0, 2.0, 0.0],
        rotation_deg_local: [0.0, 90.0, 0.0],
    };
    let moved = sketch
        .transform_entities(&[l1], &[], &spec)
        .expect("transform succeeds");
    let m1 = moved.point(p1).expect("p1").position;
    let m2 = moved.point(p2).expect("p2").position;
    let m3 = moved.point(p3).expect("p3").position;
    assert!((m1[0] - 1.0).abs() < 1e-9);
    assert!((m1[1] - 2.0).abs() < 1e-9);
    assert!((m1[2] - 2.0).abs() < 1e-9);
    assert!((m2[0] - 1.0).abs() < 1e-9);
    assert!((m2[1] - 2.0).abs() < 1e-9);
    assert!(m2[2].abs() < 1e-9);
    assert_eq!(m3, [2.0, 0.0, 1.0]);
}
