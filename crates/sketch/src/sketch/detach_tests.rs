// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::sketch::SketchSelectionTransform;

#[test]
fn detaching_upper_rectangle_edge_preserves_other_sides_under_rotation() {
    let mut sketch = Sketch2D::default();
    let p = [
        (SketchEntityId(1), [0.0, 0.0]),
        (SketchEntityId(2), [2.0, 0.0]),
        (SketchEntityId(3), [2.0, 1.0]),
        (SketchEntityId(4), [0.0, 1.0]),
    ];
    for (id, position) in p {
        sketch.add_defining_point(id, position).unwrap();
    }
    for (id, endpoints) in [
        (SketchEntityId(10), [SketchEntityId(1), SketchEntityId(2)]),
        (SketchEntityId(11), [SketchEntityId(2), SketchEntityId(3)]),
        (SketchEntityId(12), [SketchEntityId(3), SketchEntityId(4)]),
        (SketchEntityId(13), [SketchEntityId(4), SketchEntityId(1)]),
    ] {
        sketch.add_line(id, endpoints).unwrap();
    }
    assert!(sketch.has_shared_points_with_unselected(&[SketchEntityId(12)]));
    let mut next = 20u64;
    let created = sketch
        .detach_shared_points(&[SketchEntityId(12)], &mut || {
            let id = SketchEntityId(next);
            next += 1;
            Ok(id)
        })
        .unwrap();
    assert_eq!(created.len(), 2);
    assert!(!sketch.has_shared_points_with_unselected(&[SketchEntityId(12)]));
    let radians = 15.0_f64.to_radians();
    sketch
        .transform_entities(
            &[SketchEntityId(12)],
            SketchSelectionTransform::Rotate {
                center: [0.0, 1.0],
                radians,
            },
        )
        .unwrap();
    assert_eq!(
        sketch.point(SketchEntityId(3)).unwrap().position,
        [2.0, 1.0]
    );
    assert_eq!(
        sketch.point(SketchEntityId(4)).unwrap().position,
        [0.0, 1.0]
    );
    let upper = sketch.line(SketchEntityId(12)).unwrap();
    let moved = sketch.point(upper.endpoints[0]).unwrap().position;
    assert!((moved[1] - (1.0 + 2.0 * radians.sin())).abs() < 1e-12);
}
