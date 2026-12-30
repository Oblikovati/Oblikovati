// SPDX-License-Identifier: GPL-2.0-only
use super::super::{SpatialSketch, SpatialSketchRecipe};
use crate::DocumentSketches;
use serde_json::json;

/// The lines 4 and 5 share the point 2; line 4 is fixed and parallel to X. An equation curve
/// has the identity 9.
fn sketches() -> DocumentSketches {
    let sketch = json!({
        "id": 1, "name": null,
        "points": [
            {"id": 1, "position": [0.0, 0.0, 0.0]}, {"id": 2, "position": [2.0, 0.0, 0.0]},
            {"id": 3, "position": [2.0, 2.0, 0.0]}, {"id": 7, "position": [0.0, 0.0, 0.0]},
            {"id": 8, "position": [1.0, 0.0, 1.0]}
        ],
        "lines": [{"id": 4, "endpoints": [1, 2]}, {"id": 5, "endpoints": [2, 3]}],
        "equation_curves": [{
            "id": 9, "coordinate_system": "Cartesian", "expr_1": "t", "expr_2": "0",
            "expr_3": "t", "t_min": 0.0, "t_max": 1.0, "start_point": 7, "end_point": 8
        }],
        "fix_constraints": [{"id": 10, "entity": 4}],
        "axis_constraints": [{"id": 11, "line": 4, "axis": "X"}],
        "visible": true, "editing": true
    });
    let recipe: SpatialSketchRecipe = serde_json::from_value(sketch).expect("recipe");
    let mut sketches = DocumentSketches::default();
    let sketch = SpatialSketch::from_recipe(&recipe).expect("sketch");
    sketches.add_spatial(sketch).expect("new sketch");
    sketches
}

/// The points and the curves that stay after the deletion of `id`.
fn left_after(id: u64) -> [Vec<u64>; 2] {
    let mut sketches = sketches();
    sketches
        .delete_spatial_entities(&[id].into())
        .expect("deleted");
    let sketch = &sketches.spatial_sketches()[0];
    let points = sketch.points().iter().map(|it| it.id.0).collect();
    let lines = sketch.lines().iter().map(|it| it.id.0);
    let equations = sketch.equation_curves().iter().map(|it| it.id.0);
    [points, lines.chain(equations).collect()]
}

#[test]
fn an_equation_curve_goes_with_its_ends() {
    assert_eq!(left_after(9), [vec![1, 2, 3], vec![4, 5]]);
}

#[test]
fn a_line_leaves_the_point_that_another_line_uses() {
    assert_eq!(left_after(4), [vec![2, 3, 7, 8], vec![5, 9]]);
}

#[test]
fn a_shared_point_takes_both_lines_with_it() {
    assert_eq!(left_after(2), [vec![7, 8], vec![9]]);
}

#[test]
fn the_relations_of_a_deleted_line_go_too() {
    let mut sketches = sketches();
    sketches
        .delete_spatial_entities(&[4].into())
        .expect("deleted");
    let sketch = &sketches.spatial_sketches()[0];
    assert!(sketch.fix_constraints().is_empty() && sketch.axis_constraints().is_empty());
}

#[test]
fn an_unknown_entity_changes_nothing() {
    let mut sketches = sketches();
    let refused = sketches.delete_spatial_entities(&[4, 99].into());
    let refused = refused.expect_err("99 is not in the sketch").to_string();
    assert!(refused.contains("99"), "{refused}");
    assert_eq!(sketches.spatial_sketches()[0].lines().len(), 2);
}
