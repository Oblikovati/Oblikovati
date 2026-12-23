// SPDX-License-Identifier: GPL-2.0-only
//! A size of `sketch.addEntity` that uses a parameter drives the whole shape (#4426).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use serde_json::{Value, json};

const NEAR: f64 = 1.0e-7;

/// A sketch, and the parameter `size` with the value 10 mm.
fn bench_with_size() -> SketchBench {
    let mut bench = SketchBench::new();
    let size = json!({"name": "size", "expression": "10 mm"});
    bench.ok(METHOD_PARAMETERS_ADD, size);
    bench
}

fn resize(bench: &mut SketchBench, expression: &str) {
    let change = json!({"name": "size", "expression": expression});
    bench.ok(METHOD_PARAMETERS_SET, change);
}

fn positions(row: &Value) -> Vec<[f64; 2]> {
    serde_json::from_value(row["points"].clone()).expect("points")
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn near(actual: f64, expected: f64, subject: &str) {
    assert!(
        (actual - expected).abs() < NEAR,
        "{subject}: {actual} is not {expected}"
    );
}

fn cap_radii(bench: &mut SketchBench) -> Vec<f64> {
    let arcs = bench.of_kind("arc");
    let radii = arcs
        .iter()
        .map(|arc| arc["radius"].as_f64().expect("radius"));
    radii.collect()
}

#[test]
fn the_width_parameter_changes_both_ends_of_each_slot() {
    let straight = [
        ("centerToCenter", json!([[0, 0], [9, 0]])),
        ("overall", json!([[0, 0], [9, 3]])),
        ("slotCenter", json!([[0, 0], [5, 0]])),
    ];
    for (variant, points) in straight {
        let mut bench = bench_with_size();
        let slot = json!({"variant": variant, "points": points, "width": "size"});
        bench.add("slot", slot);
        assert_eq!(cap_radii(&mut bench).len(), 2);
        resize(&mut bench, "16 mm");
        for radius in cap_radii(&mut bench) {
            near(radius, 0.8, variant);
        }
    }
}

#[test]
fn the_width_parameter_of_a_curved_slot_changes_its_ends_and_its_sides() {
    let mut bench = bench_with_size();
    let points = json!([[0, 0], [5, 0], [0, 5]]);
    let slot = json!({"variant": "arc", "ccw": true, "points": points, "width": "size"});
    bench.add("slot", slot);
    resize(&mut bench, "16 mm");
    let radii = cap_radii(&mut bench);
    let [outer, end, inner, start] = radii[..] else {
        panic!("four arcs, got {radii:?}");
    };
    near(end, 0.8, "end");
    near(start, 0.8, "start");
    near(outer - inner, 1.6, "width");
}

#[test]
fn the_radius_parameter_keeps_a_polygon_regular() {
    // The size of a circumscribed polygon is the distance to its edges.
    let to_corner = 2.0 / (std::f64::consts::PI / 6.0).cos();
    for (variant, corner) in [("inscribed", 2.0), ("circumscribed", to_corner)] {
        let mut bench = bench_with_size();
        let polygon = json!({"variant": variant, "points": [[1, 1]], "sides": 6, "radius": "size"});
        bench.add("polygon", polygon);
        resize(&mut bench, "20 mm");
        let circle = &bench.of_kind("circle")[0];
        let center = positions(circle)[0];
        let edges = bench.of_kind("line");
        assert_eq!(edges.len(), 6);
        for edge in edges {
            let [a, b] = positions(&edge)[..] else {
                panic!("{edge}")
            };
            near(distance(center, a), corner, variant);
            near(distance(a, b), corner, variant);
        }
    }
}

#[test]
fn the_two_radii_of_an_ellipse_keep_their_parameters() {
    let mut bench = bench_with_size();
    let ellipse = json!({"points": [[0, 0]], "majorRadius": "size * 2", "minorRadius": "size / 2"});
    bench.add("ellipse", ellipse);
    resize(&mut bench, "30 mm");
    let body = json!({"sketchIndex": bench.sketch});
    let listed = bench.ok(METHOD_SKETCH_DIMENSIONS, body);
    let expected = [("ellipseRadius", 6.0), ("ellipseMinorRadius", 1.5)];
    for (row, (kind, radius)) in listed["dimensions"]
        .as_array()
        .unwrap()
        .iter()
        .zip(expected)
    {
        assert_eq!(row["kind"], kind);
        near(row["value"].as_f64().unwrap(), radius, kind);
    }
}

#[test]
fn a_literal_size_makes_no_dimension_and_one_undo_removes_a_kept_one() {
    let mut bench = bench_with_size();
    let dimensions = |bench: &mut SketchBench| {
        let body = json!({"sketchIndex": bench.sketch});
        let listed = bench.ok(METHOD_SKETCH_DIMENSIONS, body);
        listed["dimensions"].as_array().map_or(0, Vec::len)
    };
    let slot = |width: &str| json!({"points": [[0, 0], [9, 0]], "width": width});
    bench.add("slot", slot("5 mm"));
    assert_eq!(dimensions(&mut bench), 0);
    let before = bench.entities().len();
    bench.add("slot", slot("size"));
    assert_eq!(dimensions(&mut bench), 1);
    bench.workspace.undo(bench.document).expect("undo");
    assert_eq!(dimensions(&mut bench), 0);
    assert_eq!(bench.entities().len(), before);
}
