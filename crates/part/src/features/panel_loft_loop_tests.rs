// SPDX-License-Identifier: GPL-2.0-only
//! A Loft through closed loops of one 3D sketch (#4430).
use super::super::PartFeatureKind as Kind;
use super::super::test_args_fixture::{Fixture, fixture, selected};
use crate::feature::part::PartFeatureDefinition as Definition;
use crate::feature::sketch_loft::SketchLoftDefinition;
use crate::spatial_sketch::SpatialSketch;
use oblikovati_api::wire::featureargs::KIND_LOFT;
use serde_json::{Value, json};

const SKETCH: u64 = 90;

/// Rectangles of 2 x 1 cm in the planes x = 0, 1 and 3, and one open chain.
fn over_three_loops() -> Fixture {
    let mut part = fixture();
    let (mut points, mut lines) = (Vec::new(), Vec::new());
    for (first, x) in (100..).step_by(10).zip([0.0, 1.0, 3.0]) {
        let corners = [[x, 0.0, 0.0], [x, 2.0, 0.0], [x, 2.0, 1.0], [x, 0.0, 1.0]];
        for (id, position) in (first..).zip(corners) {
            points.push(json!({"id": id, "position": position}));
            let end = first + (id - first + 1) % 4;
            lines.push(json!({"id": id + 4, "endpoints": [id, end]}));
        }
    }
    points.push(json!({"id": 200, "position": [9.0, 0.0, 0.0]}));
    points.push(json!({"id": 201, "position": [9.0, 1.0, 0.0]}));
    lines.push(json!({"id": 202, "endpoints": [200, 201]}));
    let recipe = serde_json::from_value(json!({
        "id": SKETCH, "name": "3D Sketch1", "visible": true, "editing": false,
        "points": points, "lines": lines
    }));
    let sketch = SpatialSketch::from_recipe(&recipe.unwrap()).unwrap();
    let added = part.doc.edit_spatial_sketches(|sketches, _, _| {
        sketches.add_spatial(sketch).unwrap();
        Ok(())
    });
    added.unwrap();
    part
}

fn through(profiles: &[i64]) -> Value {
    let section =
        |index: &i64| json!({"sketchIndex": 0, "sketch3dIndex": 0, "profileIndex": index});
    json!({"sections": profiles.iter().map(section).collect::<Vec<_>>()})
}

#[test]
fn a_loft_goes_through_the_loops_of_one_3d_sketch_and_comes_back_from_the_file() {
    let mut part = over_three_loops();
    part.add(KIND_LOFT, through(&[0, 1, 2]));
    part.assert_volume(6.0);
    part.assert_panel_shows_all_inputs();
    let Definition::SketchLoft(loft) = part.last() else {
        panic!("expected a loft");
    };
    assert!(loft.source_sketches().all(|id| id.0 == SKETCH));
    let text = serde_json::to_string(loft.recipe()).unwrap();
    let restored = SketchLoftDefinition::from_recipe(serde_json::from_str(&text).unwrap());
    assert_eq!(restored.unwrap(), **loft);
}

#[test]
fn the_panel_makes_the_same_loft_as_the_api() {
    let mut part = over_three_loops();
    let picks = [0, 2].map(|index| format!("sketch:{SKETCH}/profile/{index}"));
    let sections = ("sections", selected(picks.each_ref().map(String::as_str)));
    part.panel(Kind::Loft, &[sections]);
    part.assert_volume(6.0);
}

#[test]
fn a_loop_that_is_not_there_or_comes_twice_is_refused() {
    let mut part = over_three_loops();
    let mut refused = |args: Value, reason: &str| {
        let cause = part.try_add(KIND_LOFT, args).expect_err(reason);
        assert!(cause.contains(reason), "{reason}: {cause}");
    };
    // The open chain has no index.
    refused(through(&[0, 3]), "one of its 3 closed loops");
    refused(through(&[1, 1]), "different closed profiles");
    refused(through(&[0, -1]), "zero or more");
    let mut other = through(&[0, 1]);
    other["sections"][1]["sketch3dIndex"] = json!(4);
    refused(other, "a 3D sketch below 1");
}
