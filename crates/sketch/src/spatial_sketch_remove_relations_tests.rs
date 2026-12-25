// SPDX-License-Identifier: GPL-2.0-only
use super::super::{SpatialSketch, SpatialSketchRecipe};
use crate::DocumentSketches;
use oblikovati_foundation::RecipeIdAllocator;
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
    let removed = sketches.remove_spatial_relations(&BTreeSet::from([4]), &mut ids());
    assert_eq!(removed.expect("removed"), 1);
    let sketch = &sketches.spatial_sketches()[0];
    assert!(sketch.fix_constraints().is_empty());
    assert_eq!(sketch.axis_constraints().len(), 1);
    assert_eq!(sketch.lines().len(), 1);
}

#[test]
fn an_unknown_relation_changes_nothing() {
    let mut sketches = sketches();
    let refused = sketches.remove_spatial_relations(&BTreeSet::from([4, 9]), &mut ids());
    let refused = refused.expect_err("9 is not a relation").to_string();
    assert!(refused.contains('9'), "{refused}");
    assert_eq!(sketches.spatial_sketches()[0].fix_constraints().len(), 1);
}

/// The identities 1 to 9 are in use.
fn ids() -> RecipeIdAllocator {
    let mut ids = RecipeIdAllocator::default();
    ids.reserve_through(9);
    ids
}

/// The lines 4 and 5 share the point 2.
fn corner() -> DocumentSketches {
    let sketch = json!({
        "id": 1, "name": null,
        "points": [
            {"id": 1, "position": [0.0, 0.0, 0.0]},
            {"id": 2, "position": [2.0, 0.0, 0.0]},
            {"id": 3, "position": [2.0, 2.0, 0.0]}
        ],
        "lines": [{"id": 4, "endpoints": [1, 2]}, {"id": 5, "endpoints": [2, 3]}],
        "visible": true, "editing": true
    });
    let recipe: SpatialSketchRecipe = serde_json::from_value(sketch).expect("recipe");
    let mut sketches = DocumentSketches::default();
    let sketch = SpatialSketch::from_recipe(&recipe).expect("sketch");
    sketches.add_spatial(sketch).expect("new sketch");
    sketches
}

#[test]
fn a_shared_end_becomes_two_ends_at_the_same_place() {
    let mut sketches = corner();
    let removed = sketches.remove_spatial_relations(&BTreeSet::from([2]), &mut ids());
    assert_eq!(removed.expect("removed"), 1);
    let sketch = &sketches.spatial_sketches()[0];
    let [first, second] = [0, 1].map(|line| sketch.lines()[line].endpoints);
    assert_eq!((first[1].0, second[0].0), (2, 10));
    let place = |id| sketch.point(id).expect("an end").position;
    assert_eq!(place(first[1]), place(second[0]));
}

#[test]
fn the_end_of_one_curve_is_not_a_relation() {
    let refused = corner().remove_spatial_relations(&BTreeSet::from([1]), &mut ids());
    assert!(
        refused
            .expect_err("one curve only")
            .to_string()
            .contains('1')
    );
}
