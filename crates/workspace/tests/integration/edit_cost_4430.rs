// SPDX-License-Identifier: GPL-2.0-only
//! One edit of a part evaluates each changed feature one time, also when a sketch is on a body and
//! has a linked projection (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use serde_json::{Value, json};

const FEATURES: u64 = 5;
/// The name "end-edge" in a key.
const END_EDGE: &str = "656e642d65646765";

fn add_sketch(bench: &mut SketchBench) {
    let created = bench.ok(METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    bench.sketch = created["sketchIndex"].as_i64().expect("sketch");
}

/// Each extrusion makes two parameters: the distance and the angle of its taper.
fn extrude(bench: &mut SketchBench, operation: &str, distance: &str) {
    let args = json!({"sketchIndex": bench.sketch, "profileIndex": 0, "distance": distance,
        "operation": operation});
    let feature = json!({"kind": "extrude", "args": args});
    bench.ok(METHOD_FEATURES_ADD, feature);
}

/// A plate with cylinders on it, and an empty sketch after them.
fn plate() -> SketchBench {
    let mut bench = SketchBench::new();
    bench.add("rectangle", json!({"points": [[-1.0, -1.0], [20.0, 20.0]]}));
    extrude(&mut bench, "new", "5 mm");
    for index in 1..FEATURES {
        add_sketch(&mut bench);
        let center = [2.0 * index as f64, 1.0];
        bench.add("circle", json!({"points": [center], "radius": "4 mm"}));
        extrude(&mut bench, "join", "12 mm");
    }
    add_sketch(&mut bench);
    bench
}

fn evaluations(bench: &mut SketchBench) -> u64 {
    let part = bench.workspace.evaluate_part(bench.document);
    part.expect("part").stats().total_service_evaluations
}

/// The circle at the end of the last cylinder.
fn circular_edge(bench: &mut SketchBench) -> Value {
    let keys = bench.ok(METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let edges = keys["bodies"][0]["edges"].as_array().expect("edges").iter();
    let keys = edges.map(|edge| &edge["key"]);
    let mut circles = keys.filter(|key| key.as_str().expect("key").contains(END_EDGE));
    circles.next_back().expect("a circular edge").clone()
}

/// The features that the evaluation built again for one edit.
fn cost(bench: &mut SketchBench, method: &str, change: Value) -> u64 {
    let before = evaluations(bench);
    bench.ok(method, change);
    evaluations(bench) - before
}

fn assert_each_feature_once(bench: &mut SketchBench) {
    let line = json!({"sketchIndex": bench.sketch, "kind": "line", "points": [[0, 1], [3, 5]]});
    assert_eq!(cost(bench, METHOD_SKETCH_ADD_ENTITY, line), 0, "a line");
    let last = format!("d{}", 2 * (FEATURES - 1));
    for (name, expected) in [(last.as_str(), 1), ("d0", FEATURES)] {
        let row = bench.ok(METHOD_PARAMETERS_GET, json!({"name": name}));
        let size = format!("{} + 1 mm", row["expression"].as_str().expect("expression"));
        let change = json!({"name": name, "expression": size});
        assert_eq!(
            cost(bench, METHOD_PARAMETERS_SET, change),
            expected,
            "{name}"
        );
    }
}

#[test]
fn an_edit_builds_each_changed_feature_one_time() {
    let mut bench = plate();
    assert_each_feature_once(&mut bench);
    let edge = circular_edge(&mut bench);
    let reference = format!("edge:{}", edge.as_str().expect("key"));
    let args = json!({"sketchIndex": bench.sketch, "refs": [reference], "mode": "linked"});
    bench.ok(METHOD_SKETCH_PROJECT, args);
    assert_each_feature_once(&mut bench);
    add_sketch(&mut bench);
    let place = json!({"sketchIndex": bench.sketch, "origin": {"topologyKey": edge}});
    bench.ok(METHOD_SKETCH_SET_COORDINATE_FRAME, place);
    assert_each_feature_once(&mut bench);
}
