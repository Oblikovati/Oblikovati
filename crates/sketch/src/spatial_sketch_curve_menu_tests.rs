// SPDX-License-Identifier: GPL-2.0-only
use super::super::{SpatialSketch, SpatialSketchRecipe};
use crate::DocumentSketches;
use serde_json::json;

/// Curves on faces: 10 with three points, 11 with two, and 12 with a path on a curved face. The
/// included curve 13 follows an edge.
fn open_sketch() -> DocumentSketches {
    let on_face = |id: u64, fits: &[u64], path: &[[f64; 3]]| json!({"id": id, "ordinal": id, "face_index": 0, "fit_points": fits, "path": path});
    let recipe = json!({
        "id": 1, "name": null, "lines": [], "visible": true, "editing": true,
        "points": [
            {"id": 1, "position": [0.0, 0.0, 0.0]}, {"id": 2, "position": [2.0, 0.0, 0.0]},
            {"id": 3, "position": [1.0, 1.0, 0.0]}
        ],
        "curves_on_face": [
            on_face(10, &[1, 2, 3], &[]), on_face(11, &[1, 2], &[]),
            on_face(12, &[1, 2, 3], &[[0.0; 3], [2.0, 0.0, 0.0], [1.0, 1.0, 0.0]])
        ],
        "included_curves": [
            {"id": 13, "endpoints": [1, 2], "samples": [], "source_edge_key": [7]}
        ]
    });
    let recipe: SpatialSketchRecipe = serde_json::from_value(recipe).expect("recipe");
    let mut sketches = DocumentSketches::default();
    let sketch = SpatialSketch::from_recipe(&recipe).expect("sketch");
    sketches.add_spatial(sketch).expect("new sketch");
    sketches
}

#[test]
fn close_spline_makes_a_ring_and_opens_it_again() {
    let mut sketches = open_sketch();
    for closed in [true, false] {
        sketches.switch_spatial_ring(10).expect("switched");
        let sketch = &sketches.spatial_sketches()[0];
        let curve = &sketch.curves_on_face()[0];
        assert_eq!(curve.closed, closed);
        let samples = sketch.curve_on_face_samples(curve).expect("samples");
        assert_eq!(samples.first() == samples.last(), closed);
    }
}

#[test]
fn close_spline_refuses_a_curve_that_cannot_be_a_ring() {
    let mut sketches = open_sketch();
    for (id, cause) in [
        (11, "3 points or more, got 2"),
        (12, "flat face"),
        (13, "entity 13"),
    ] {
        let refused = sketches.switch_spatial_ring(id);
        let refused = refused.expect_err("no ring").to_string();
        assert!(refused.contains(cause), "{refused}");
    }
}

#[test]
fn break_link_works_one_time_for_each_curve_with_a_source() {
    let mut sketches = open_sketch();
    for id in [10, 13] {
        sketches.break_spatial_link(id).expect("link");
        let again = sketches.break_spatial_link(id);
        assert!(again.expect_err("free").to_string().contains("no link"));
    }
    let sketch = &sketches.spatial_sketches()[0];
    assert!(sketch.curves_on_face()[0].link_broken && sketch.included_curves()[0].link_broken);
    let point = sketches.break_spatial_link(1);
    assert!(point.expect_err("a point").to_string().contains("entity 1"));
}
