// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::document_sketch::DocumentSketchId;

#[test]
fn with_moved_point_updates_position_and_rejects_invalid_inputs() {
    let p1 = SketchEntityId(1);
    let p2 = SketchEntityId(2);
    let line_id = SketchEntityId(3);
    let sketch = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        vec![
            SpatialSketchPoint {
                id: p1,
                position: [0.0, 0.0, 0.0],
            },
            SpatialSketchPoint {
                id: p2,
                position: [5.0, 0.0, 0.0],
            },
        ],
        vec![SpatialSketchLine {
            id: line_id,
            endpoints: [p1, p2],
            construction: false,
        }],
    )
    .unwrap();

    let moved = sketch
        .clone()
        .with_moved_point(p1, [1.5, -2.5, 3.0])
        .unwrap();
    assert_eq!(moved.point(p1).unwrap().position, [1.5, -2.5, 3.0]);
    assert_eq!(moved.point(p2).unwrap().position, [5.0, 0.0, 0.0]);
    assert_eq!(moved.lines().len(), 1);
    assert_eq!(moved.lines()[0].endpoints, [p1, p2]);

    assert!(
        sketch
            .clone()
            .with_moved_point(SketchEntityId(99), [1.0, 2.0, 3.0])
            .is_err()
    );
    assert!(sketch.with_moved_point(p1, [f64::NAN, 0.0, 0.0]).is_err());
}
