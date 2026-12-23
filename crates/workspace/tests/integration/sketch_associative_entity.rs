// SPDX-License-Identifier: GPL-2.0-only
//! `sketch.addEntity` and `sketch.addAssociativeEntity` make their entities with the same code
//! (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use serde_json::{Value, json};

const METHODS: [&str; 2] = [
    METHOD_SKETCH_ADD_ENTITY,
    METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY,
];

fn body(bench: &SketchBench, fields: Value) -> Value {
    let mut body = json!({"sketchIndex": bench.sketch});
    let fields = fields.as_object().expect("fields").clone();
    body.as_object_mut().expect("body").extend(fields);
    body
}

fn add(bench: &mut SketchBench, method: &str, fields: Value) -> Value {
    let request = body(bench, fields);
    bench.ok(method, request)
}

fn refuse(bench: &mut SketchBench, method: &str, fields: Value) -> String {
    let request = body(bench, fields);
    bench.call(method, request).expect_err("a refusal")
}

fn circle_radius(bench: &mut SketchBench) -> f64 {
    let circles = bench.of_kind("circle");
    circles[0]["radius"].as_f64().expect("radius")
}

#[test]
fn the_associative_method_reads_points_in_centimetres_and_replies_with_them() {
    let mut bench = SketchBench::new();
    let line = json!({"kind": "line", "points": [[0, 1], [3, 5]], "construction": true});
    let reply = add(&mut bench, METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY, line);
    assert_eq!(reply["pointIds"].as_array().map(Vec::len), Some(2));
    let line = &bench.of_kind("line")[0];
    assert_eq!(line["id"], reply["entityId"]);
    assert_eq!(line["points"], json!([[0.0, 1.0], [3.0, 5.0]]));
    assert_eq!(line["construction"], true);
}

#[test]
fn a_circle_keeps_the_parameter_of_its_radius_with_the_two_methods() {
    for method in METHODS {
        let mut bench = SketchBench::new();
        bench.ok(
            METHOD_PARAMETERS_ADD,
            json!({"name": "bore", "expression": "10 mm"}),
        );
        let circle = json!({"kind": "circle", "points": [[0, 0]], "radius": "bore + 2 mm"});
        add(&mut bench, method, circle);
        assert!((circle_radius(&mut bench) - 1.2).abs() < 1e-9, "{method}");
        bench.ok(
            METHOD_PARAMETERS_SET,
            json!({"name": "bore", "expression": "20 mm"}),
        );
        assert!((circle_radius(&mut bench) - 2.2).abs() < 1e-9, "{method}");
    }
}

#[test]
fn a_size_that_cannot_keep_its_parameter_is_refused_and_adds_nothing() {
    for method in METHODS {
        let mut bench = SketchBench::new();
        bench.ok(
            METHOD_PARAMETERS_ADD,
            json!({"name": "wide", "expression": "10 mm"}),
        );
        let before = bench.entities().len();
        for (field, fields) in [
            (
                "width",
                json!({"kind": "slot", "points": [[0, 0], [9, 0]], "width": "wide"}),
            ),
            (
                "majorRadius",
                json!({"kind": "ellipse", "points": [[0, 0]], "majorRadius": "wide", "minorRadius": "2 mm"}),
            ),
            (
                "radius",
                json!({"kind": "polygon", "points": [[0, 0]], "sides": 5, "radius": "wide"}),
            ),
        ] {
            let cause = refuse(&mut bench, method, fields);
            assert!(cause.contains(field) && cause.contains("wide"), "{cause}");
        }
        assert_eq!(bench.entities().len(), before);
    }
}

#[test]
fn a_missing_or_wrong_size_is_refused_with_its_name() {
    for method in METHODS {
        let mut bench = SketchBench::new();
        for radius in ["", "30 deg", "-1 mm"] {
            let circle = json!({"kind": "circle", "points": [[0, 0]], "radius": radius});
            let cause = refuse(&mut bench, method, circle);
            assert!(cause.contains("radius"), "{radius:?}: {cause}");
        }
        let short = json!({"kind": "arc", "points": [[0, 0], [1, 0]]});
        assert!(refuse(&mut bench, method, short).contains("3 points"));
    }
}
