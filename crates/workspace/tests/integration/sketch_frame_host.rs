// SPDX-License-Identifier: GPL-2.0-only
//! The coordinate frame of a sketch, and a projection that uses the frame (#4426).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use serde_json::{Value, json};

const NEAR: f64 = 1.0e-9;

fn near(actual: &Value, expected: [f64; 3], subject: &str) {
    let actual: Vec<f64> = serde_json::from_value(actual.clone()).expect("three numbers");
    let same = |(a, e): (&f64, &f64)| (a - e).abs() < NEAR;
    assert!(
        actual.len() == 3 && actual.iter().zip(&expected).all(same),
        "{subject}: {actual:?} is not {expected:?}"
    );
}

fn frame(bench: &mut SketchBench) -> Value {
    let body = json!({"sketchIndex": bench.sketch});
    bench.ok(METHOD_SKETCH_GET_COORDINATE_FRAME, body)
}

fn edit(bench: &SketchBench, change: Value) -> Value {
    let mut body = change;
    body["sketchIndex"] = json!(bench.sketch);
    body
}

fn aligned_to_y() -> Value {
    json!({"alignment": {"axis": "origin/axis/y", "axisIsX": true, "reverse": false}})
}

#[test]
fn an_alignment_turns_the_axes_of_the_sketch() {
    let mut bench = SketchBench::new();
    let change = edit(&bench, aligned_to_y());
    let preview = bench.ok(METHOD_SKETCH_PREVIEW_COORDINATE_FRAME, change.clone());
    near(
        &frame(&mut bench)["xAxis"],
        [1., 0., 0.],
        "a preview changes nothing",
    );
    let changed = bench.ok(METHOD_SKETCH_SET_COORDINATE_FRAME, change);
    let read = frame(&mut bench);
    for view in [&preview, &changed, &read] {
        near(&view["xAxis"], [0., 1., 0.], "x axis");
        near(&view["yAxis"], [-1., 0., 0.], "y axis");
        near(&view["normal"], [0., 0., 1.], "normal");
    }
}

#[test]
fn an_origin_change_keeps_the_alignment() {
    let mut bench = SketchBench::new();
    let turn = edit(&bench, aligned_to_y());
    bench.ok(METHOD_SKETCH_SET_COORDINATE_FRAME, turn);
    let shift = edit(&bench, json!({"origin": {"position": [1, 2, 0]}}));
    bench.ok(METHOD_SKETCH_SET_COORDINATE_FRAME, shift);
    let read = frame(&mut bench);
    near(&read["origin"], [1., 2., 0.], "origin");
    near(&read["xAxis"], [0., 1., 0.], "x axis");
}

#[test]
fn an_edit_of_a_different_generation_is_refused() {
    let mut bench = SketchBench::new();
    let read = frame(&mut bench)["generation"]
        .as_u64()
        .expect("generation");
    let mut change = edit(&bench, aligned_to_y());
    change["expectedGeneration"] = json!(read);
    bench.ok(METHOD_SKETCH_SET_COORDINATE_FRAME, change.clone());
    let cause = bench
        .call(METHOD_SKETCH_SET_COORDINATE_FRAME, change)
        .expect_err("the document changed");
    assert!(cause.contains("expectedGeneration"), "{cause}");
}

#[test]
fn an_unusable_frame_edit_is_refused_and_changes_nothing() {
    let mut bench = SketchBench::new();
    let before = frame(&mut bench);
    let normal = json!({"axis": "origin/axis/z", "axisIsX": true, "reverse": false});
    let refused = [
        (json!({}), "expected one of the two"),
        (json!({"alignment": normal}), "in-plane projection"),
        (json!({"origin": {}}), "exactly one of"),
        (
            json!({"origin": {"sketchEntityKey": "a"}}),
            "a sketch point cannot be the origin",
        ),
        (json!({"origin": {"datumRef": "point/99"}}), "99"),
    ];
    for (change, named) in refused {
        let change = edit(&bench, change);
        let cause = bench
            .call(METHOD_SKETCH_SET_COORDINATE_FRAME, change.clone())
            .expect_err("a refusal");
        assert!(cause.contains(named), "{change}: {cause}");
        assert_eq!(frame(&mut bench), before, "{change}");
    }
}

/// A second sketch on a plane that is parallel to YZ; the bench then edits it.
fn sketch_on_offset_plane(bench: &mut SketchBench) {
    let plane = json!({"kind": "plane-offset", "refs": ["origin/plane/yz"], "offset": "50 mm"});
    let index = bench.ok(METHOD_WORK_PLANES_CREATE, plane)["index"].clone();
    let created = bench.ok(METHOD_SKETCH_CREATE, json!({"workPlaneIndex": index}));
    bench.sketch = created["sketchIndex"].as_i64().expect("sketch");
}

#[test]
fn a_projection_uses_the_plane_of_a_sketch_on_a_work_plane() {
    let mut bench = SketchBench::new();
    let line = bench.add("line", json!({"points": [[1, 2], [4, 7]]}));
    sketch_on_offset_plane(&mut bench);
    let body = json!({"sketchIndex": bench.sketch, "refs": [format!("entity:{line}")]});
    bench.ok(METHOD_SKETCH_PROJECT, body);
    let view = frame(&mut bench);
    near(&view["origin"], [5., 0., 0.], "origin");
    let axis = |name: &str| -> Vec<f64> { serde_json::from_value(view[name].clone()).expect(name) };
    let (x_axis, y_axis) = (axis("xAxis"), axis("yAxis"));
    let expected = [2., 7.].map(|y| [x_axis[1] * y, y_axis[1] * y]);
    let lines = bench.of_kind("line");
    let points: Vec<[f64; 2]> = serde_json::from_value(lines[0]["points"].clone()).expect("points");
    for (point, expected) in points.iter().zip(expected) {
        let miss = (point[0] - expected[0]).hypot(point[1] - expected[1]);
        assert!(miss < NEAR, "{point:?} is not {expected:?}");
    }
}
