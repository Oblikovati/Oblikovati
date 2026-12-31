// SPDX-License-Identifier: GPL-2.0-only
use super::super::{SpatialSketch, SpatialSketchRecipe};
use serde_json::{Value, json};

/// A square through the points 1 to 4 in the plane x = 2. Its third line goes against the others.
fn square_and(more: Value) -> SpatialSketch {
    let mut sketch = json!({
        "id": 1, "name": null, "visible": true, "editing": false,
        "points": [
            {"id": 1, "position": [2.0, 0.0, 0.0]}, {"id": 2, "position": [2.0, 3.0, 0.0]},
            {"id": 3, "position": [2.0, 3.0, 3.0]}, {"id": 4, "position": [2.0, 0.0, 3.0]},
            {"id": 5, "position": [9.0, 9.0, 9.0]}
        ],
        "lines": [
            {"id": 11, "endpoints": [1, 2]}, {"id": 12, "endpoints": [2, 3]},
            {"id": 13, "endpoints": [4, 3]}, {"id": 14, "endpoints": [4, 1]}
        ]
    });
    let rows = more.as_object().expect("rows").clone();
    sketch.as_object_mut().expect("sketch").extend(rows);
    let recipe: SpatialSketchRecipe = serde_json::from_value(sketch).expect("recipe");
    SpatialSketch::from_recipe(&recipe).expect("sketch")
}

#[test]
fn a_loop_has_its_lines_in_the_order_of_the_boundary() {
    let circle = json!([{
        "id": 20, "center": [0.0, 0.0, 5.0], "radius": 2.0,
        "normal": [0.0, 0.0, 1.0], "x_axis": [1.0, 0.0, 0.0]
    }]);
    let loops = square_and(json!({"circles": circle})).closed_loops();
    let [square, circle] = loops.as_slice() else {
        panic!("expected a square and a circle, got {loops:?}");
    };
    let boundary: Vec<_> = square
        .boundary
        .iter()
        .map(|(id, back)| (id.0, *back))
        .collect();
    assert_eq!(
        boundary,
        [(11, false), (12, false), (13, true), (14, false)]
    );
    assert_eq!(
        (square.area, square.normal, square.vertices),
        (9.0, [1.0, 0.0, 0.0], 4)
    );
    assert_eq!((circle.boundary[0].0.0, circle.vertices), (20, 1));
}

#[test]
fn an_open_or_a_branched_chain_makes_no_loop() {
    let open = json!({"lines": [
        {"id": 11, "endpoints": [1, 2]}, {"id": 12, "endpoints": [2, 3]},
        {"id": 13, "endpoints": [3, 4]}
    ]});
    assert!(square_and(open).closed_loops().is_empty());
    let branched = json!({"lines": [
        {"id": 11, "endpoints": [1, 2]}, {"id": 12, "endpoints": [2, 3]},
        {"id": 13, "endpoints": [3, 1]}, {"id": 14, "endpoints": [1, 5]}
    ]});
    assert!(square_and(branched).closed_loops().is_empty());
}
