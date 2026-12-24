// SPDX-License-Identifier: GPL-2.0-only
use super::super::{SpatialSketch, SpatialSketchRecipe};
use crate::DocumentSketches;
use serde_json::json;
use std::collections::BTreeSet;

/// One line that is fixed (relation 4) and parallel to the X axis (relation 5).
fn sketches() -> DocumentSketches {
    let sketch = json!({
        "id": 1, "name": null,
        "points": [{"id": 1, "position": [0.0, 0.0, 0.0]}, {"id": 2, "position": [2.0, 0.0, 0.0]}],
        "lines": [{"id": 3, "endpoints": [1, 2]}],
        "fix_constraints": [{"id": 4, "entity": 3}],
        "axis_constraints": [{"id": 5, "line": 3, "axis": "X"}],
        "visible": true, "editing": true
    });
    let recipe: SpatialSketchRecipe = serde_json::from_value(sketch).expect("recipe");
    let mut sketches = DocumentSketches::default();
    let sketch = SpatialSketch::from_recipe(&recipe).expect("sketch");
    sketches.add_spatial(sketch).expect("new sketch");
    sketches
}

#[test]
fn only_the_named_relation_goes() {
    let mut sketches = sketches();
    let removed = sketches.remove_spatial_relations(&BTreeSet::from([4]));
    assert_eq!(removed.expect("removed"), 1);
    let sketch = &sketches.spatial_sketches()[0];
    assert!(sketch.fix_constraints().is_empty());
    assert_eq!(sketch.axis_constraints().len(), 1);
    assert_eq!(sketch.lines().len(), 1);
}

#[test]
fn an_unknown_relation_changes_nothing() {
    let mut sketches = sketches();
    let refused = sketches.remove_spatial_relations(&BTreeSet::from([4, 9]));
    let refused = refused.expect_err("9 is not a relation").to_string();
    assert!(refused.contains('9'), "{refused}");
    assert_eq!(sketches.spatial_sketches()[0].fix_constraints().len(), 1);
}
