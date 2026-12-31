// SPDX-License-Identifier: GPL-2.0-only
use super::super::SpatialSketch;
use crate::{DocumentSketches, sketch::Sketch2D, sketch::SketchEntityId};
use oblikovati_foundation::RecipeIdAllocator;
use serde_json::json;

fn open_sketch() -> (DocumentSketches, RecipeIdAllocator) {
    let recipe = json!({
        "id": 1, "name": null, "points": [], "lines": [], "visible": true, "editing": true
    });
    let recipe = serde_json::from_value(recipe).expect("recipe");
    let mut sketches = DocumentSketches::default();
    let sketch = SpatialSketch::from_recipe(&recipe).expect("sketch");
    sketches.add_spatial(sketch).expect("new sketch");
    (
        sketches,
        RecipeIdAllocator::restore(Some(100), &[]).expect("ids"),
    )
}

const PLACES: [[f64; 3]; 3] = [[0.0; 3], [1.0, 0.0, 2.0], [1.0, 3.0, 2.0]];

#[test]
fn each_form_has_one_point_for_each_position() {
    let count = |form: usize| {
        let (mut sketches, mut ids) = open_sketch();
        let added = match form {
            0 => sketches.add_spatial_points(&PLACES, &mut ids),
            1 => sketches.add_spatial_polyline(&PLACES, &mut ids),
            _ => sketches.add_spatial_spline(&PLACES, &mut ids),
        };
        added.expect("the import");
        let recipe = sketches.spatial_sketches()[0].recipe();
        let places: Vec<_> = recipe.points.iter().map(|it| it.position).collect();
        assert_eq!(places, PLACES);
        [recipe.lines.len(), recipe.splines.len()]
    };
    assert_eq!([count(0), count(1), count(2)], [[0, 0], [2, 0], [0, 1]]);
}

#[test]
fn too_few_positions_make_no_curve() {
    let (mut sketches, mut ids) = open_sketch();
    let one = sketches.add_spatial_polyline(&PLACES[..1], &mut ids);
    assert!(one.expect_err("no line").to_string().contains("got 1"));
    let two = sketches.add_spatial_spline(&PLACES[..2], &mut ids);
    assert!(two.expect_err("no spline").to_string().contains("got 2"));
    assert!(sketches.spatial_sketches()[0].recipe().points.is_empty());
}

/// Two lines with a common corner, a circle, and the same half turn in the two directions.
fn drawing() -> Sketch2D {
    let mut flat = Sketch2D::default();
    let places = [
        [0.0, 0.0],
        [2.0, 0.0],
        [2.0, 1.0],
        [5.0, 5.0],
        [6.0, 5.0],
        [4.0, 5.0],
    ];
    for (id, at) in (1..).zip(places) {
        flat.add_defining_point(SketchEntityId(id), at)
            .expect("a point");
    }
    let id = SketchEntityId;
    flat.add_line(id(10), [id(1), id(2)]).expect("a line");
    flat.add_line(id(11), [id(2), id(3)]).expect("a line");
    flat.add_circle(id(12), id(3), 0.5).expect("a circle");
    for (arc, turns_left) in [(13, true), (14, false)] {
        flat.add_arc(id(arc), id(4), [id(5), id(6)], turns_left)
            .expect("an arc");
    }
    flat
}

#[test]
fn a_flat_drawing_keeps_its_common_points_and_the_turn_of_its_arcs() {
    let (mut sketches, mut ids) = open_sketch();
    sketches
        .add_flat_curves(&drawing(), &mut ids)
        .expect("the import");
    let sketch = &sketches.spatial_sketches()[0];
    let recipe = sketch.recipe();
    assert_eq!(recipe.lines[0].endpoints[1], recipe.lines[1].endpoints[0]);
    assert_eq!((recipe.circles.len(), recipe.arcs.len()), (1, 2));
    let axes: Vec<_> = recipe.arcs.iter().map(|arc| arc.normal[2]).collect();
    assert_eq!(axes, [1.0, -1.0]);
}
