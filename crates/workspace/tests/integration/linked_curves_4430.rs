// SPDX-License-Identifier: GPL-2.0-only
//! Linked projections of a circle and a spline follow their sketch and the tilt of their own plane.

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::ToolLaunchMode;
use serde_json::{Value, json};

const NEAR: f64 = 1.0e-7;

/// A sketch on a plane that has an angle of 60 degrees to XY about the X axis.
fn sketch_on_tilted_plane(bench: &mut SketchBench) {
    let plane = json!({
        "kind": "line-plane-angle",
        "refs": ["origin/axis/x", "origin/plane/xy"],
        "angle": "60 deg",
    });
    let index = bench.ok(METHOD_WORK_PLANES_CREATE, plane)["index"].clone();
    let created = bench.ok(METHOD_SKETCH_CREATE, json!({"workPlaneIndex": index}));
    bench.sketch = created["sketchIndex"].as_i64().expect("sketch");
}

fn project(bench: &mut SketchBench, entity: u64) {
    let body = json!({"sketchIndex": bench.sketch, "refs": [format!("entity:{entity}")]});
    bench.ok(METHOD_SKETCH_PROJECT, body);
}

fn radii(bench: &mut SketchBench) -> [f64; 2] {
    let document = bench.workspace.active_document();
    let part = document.and_then(|it| it.as_part()).expect("a part");
    let sketches = part.document().sketches().sketches();
    let copied = sketches.last().expect("the second sketch").geometry();
    copied.ellipses()[0].radii()
}

fn assert_radii(bench: &mut SketchBench, expected: [f64; 2]) {
    let found = radii(bench);
    let near = found
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() < NEAR);
    assert!(near, "{found:?} is not {expected:?}");
}

fn parameters(bench: &mut SketchBench) -> Vec<Value> {
    let listed = bench.ok(METHOD_PARAMETERS_LIST, json!({}));
    listed["parameters"].as_array().expect("parameters").clone()
}

/// Give the only parameter with the expression `old` the expression `new`.
fn change(bench: &mut SketchBench, old: &str, new: &str) {
    let rows = parameters(bench);
    let row = rows.iter().find(|row| row["expression"] == old);
    let name = row.unwrap_or_else(|| panic!("{old} in {rows:?}"))["name"].clone();
    bench.ok(
        METHOD_PARAMETERS_SET,
        json!({"name": name, "expression": new}),
    );
}

#[test]
fn a_projected_circle_follows_its_size_and_the_tilt_of_its_plane() {
    let mut bench = SketchBench::new();
    let circle = bench.add("circle", json!({"points": [[1, 2]], "radius": "20 mm"}));
    let radius = json!({
        "sketchIndex": bench.sketch, "kind": "radius", "entities": [circle], "expression": "20 mm"
    });
    bench.ok(METHOD_SKETCH_ADD_DIMENSION, radius);
    sketch_on_tilted_plane(&mut bench);
    project(&mut bench, circle);
    assert_radii(&mut bench, [2.0, 1.0]);
    change(&mut bench, "20 mm", "30 mm");
    assert_radii(&mut bench, [3.0, 1.5]);
    change(&mut bench, "60 deg", "30 deg");
    assert_radii(&mut bench, [3.0, 3.0 * 0.75_f64.sqrt()]);
}

fn spline_points(bench: &mut SketchBench) -> Vec<[f64; 2]> {
    let rows = bench.of_kind("spline");
    serde_json::from_value(rows[0]["points"].clone()).expect("points")
}

#[test]
fn a_projected_spline_gets_the_new_point_of_its_source() {
    let mut bench = SketchBench::new();
    let source = bench.sketch;
    let spline = bench.add("spline", json!({"points": [[0, 0], [1, 4], [2, 0]]}));
    sketch_on_tilted_plane(&mut bench);
    project(&mut bench, spline);
    let copied = std::mem::replace(&mut bench.sketch, source);
    bench.ok(METHOD_SKETCH_EDIT, json!({"sketchIndex": source}));
    let started = bench
        .workspace
        .start_command_in_repl("Sketch.Spline.InsertPoint", ToolLaunchMode::Create);
    started.expect("the tool");
    let picked = bench.workspace.pick_with_sketch_tool([1.0, 4.0], 0.5);
    assert_eq!(picked.error, "");
    let changed = spline_points(&mut bench);
    bench.sketch = copied;
    let followed = spline_points(&mut bench);
    assert_eq!((changed.len(), followed.len()), (4, 4));
    let frame = bench.ok(
        METHOD_SKETCH_GET_COORDINATE_FRAME,
        json!({"sketchIndex": copied}),
    );
    let along = |axis: &str, [x, y]: [f64; 2]| -> f64 {
        let axis: [f64; 3] = serde_json::from_value(frame[axis].clone()).expect("an axis");
        axis[0] * x + axis[1] * y
    };
    for (place, [u, v]) in changed.into_iter().zip(followed) {
        let miss = (along("xAxis", place) - u).hypot(along("yAxis", place) - v);
        assert!(miss < NEAR, "{place:?} is at [{u}, {v}]");
    }
}
