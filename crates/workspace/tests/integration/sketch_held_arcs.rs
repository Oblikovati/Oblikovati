// SPDX-License-Identifier: GPL-2.0-only
//! A sketch of arcs with each point held is fully constrained and healthy (extrusion-26, #4432).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::{METHOD_SKETCH_ADD_CONSTRAINT, METHOD_SKETCH_LIST};
use serde_json::{Value, json};

fn hold(bench: &mut SketchBench, point: u64) {
    let sketch = bench.sketch;
    let ground = json!({"sketchIndex": sketch, "kind": "ground", "entities": [point]});
    bench.ok(METHOD_SKETCH_ADD_CONSTRAINT, ground);
}

fn info(bench: &mut SketchBench) -> Value {
    let listed = bench.ok(METHOD_SKETCH_LIST, json!({}));
    listed["sketches"][0].clone()
}

/// Draw a quarter arc with its center at `center`, and hold its points.
fn held_quarter(bench: &mut SketchBench, [x, y]: [f64; 2]) {
    let points = json!([[x, y], [x + 2.0, y], [x, y + 2.0]]);
    let shape = json!({"variant": "centerStartEnd", "ccw": true, "points": points});
    let (_, points) = bench.add_with_points("arc", shape);
    for point in points {
        hold(bench, point);
    }
}

#[test]
fn an_arc_away_from_the_origin_is_healthy() {
    let mut bench = SketchBench::open();
    held_quarter(&mut bench, [3.0, 1.0]);
    let found = info(&mut bench);
    assert_eq!(
        (&found["dof"], &found["healthy"]),
        (&json!(0), &json!(true)),
        "{found}"
    );
}

/// The center of the arc is the origin, which the sketch holds already.
#[test]
fn an_arc_about_the_origin_is_healthy() {
    let mut bench = SketchBench::open();
    held_quarter(&mut bench, [0.0, 0.0]);
    let found = info(&mut bench);
    assert_eq!(
        (&found["dof"], &found["healthy"]),
        (&json!(0), &json!(true)),
        "{found}"
    );
}

/// The automatic relation Horizontal of the line says the same as the two held ends, thus the test
/// draws without relations.
#[test]
fn a_line_that_meets_an_arc_is_healthy() {
    let mut bench = SketchBench::open();
    bench.change_settings(json!({"persistInferredConstraints": false}));
    held_quarter(&mut bench, [3.0, 1.0]);
    let (_, ends) = bench.add_with_points("line", json!({"points": [[3, 3], [1, 3]]}));
    ends.into_iter().for_each(|end| hold(&mut bench, end));
    let found = info(&mut bench);
    assert_eq!(
        (&found["dof"], &found["healthy"]),
        (&json!(0), &json!(true)),
        "{found}"
    );
}
