// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use serde_json::json;

/// A rectangle of 4 by 3 in the plane x = 2; the last corner is `lift` away from it.
fn rectangle(lift: f64) -> SpatialSketch {
    let recipe = serde_json::from_value(json!({
        "id": 1, "name": null, "visible": true, "editing": false,
        "points": [
            {"id": 1, "position": [2.0, 0.0, 0.0]}, {"id": 2, "position": [2.0, 4.0, 0.0]},
            {"id": 3, "position": [2.0, 4.0, 3.0]}, {"id": 4, "position": [2.0 + lift, 0.0, 3.0]}
        ],
        "lines": [
            {"id": 11, "endpoints": [1, 2]}, {"id": 12, "endpoints": [2, 3]},
            {"id": 13, "endpoints": [4, 3]}, {"id": 14, "endpoints": [4, 1]}
        ]
    }))
    .expect("recipe");
    SpatialSketch::from_recipe(&recipe).expect("sketch")
}

#[test]
fn a_flat_loop_has_its_plane_and_size() {
    let sketch = rectangle(0.0);
    let boundary = loop_boundary(&sketch.closed_loops()[0].boundary);
    let found = resolve_loop(&sketch, &boundary).expect("flat loop");
    assert_eq!(found.plane.normal(), [1.0, 0.0, 0.0]);
    assert_eq!((found.center, found.diagonal), ([2.0, 2.0, 1.5], 5.0));
}

#[test]
fn a_twisted_or_an_open_loop_is_refused() {
    let twisted = rectangle(0.5);
    let boundary = loop_boundary(&twisted.closed_loops()[0].boundary);
    let cause = resolve_loop(&twisted, &boundary).err().expect("twisted");
    assert!(cause.contains("expected a flat loop"), "{cause}");
    let flat = rectangle(0.0);
    let cause = resolve_loop(&flat, &boundary[..3]).err().expect("open");
    assert!(cause.contains("expected a closed loop"), "{cause}");
}
