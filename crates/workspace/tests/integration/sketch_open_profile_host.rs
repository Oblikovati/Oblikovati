// SPDX-License-Identifier: GPL-2.0-only
//! An open line in a sketch does not remove the closed profiles of the sketch (#4426).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use serde_json::{Value, json};
use std::f64::consts::PI;

/// A rectangle of 4 cm by 2 cm, with one more line.
fn rectangle_and_line(line: Option<[[f64; 2]; 2]>) -> SketchBench {
    let mut bench = SketchBench::open();
    let corners = [[1.0, 1.0], [5.0, 1.0], [5.0, 3.0], [1.0, 3.0]];
    for side in 0..4 {
        let ends = [corners[side], corners[(side + 1) % 4]];
        bench.add("line", json!({"points": ends}));
    }
    if let Some(ends) = line {
        bench.add("line", json!({"points": ends}));
    }
    bench
}

fn profile_areas(bench: &mut SketchBench) -> Vec<f64> {
    let listed = bench.ok(METHOD_SKETCH_PROFILES, json!({"sketchIndex": bench.sketch}));
    let profiles = listed["profiles"].as_array().expect("profiles").iter();
    let mut areas: Vec<f64> = profiles
        .map(|profile| profile["area"].as_f64().expect("area"))
        .collect();
    areas.sort_by(f64::total_cmp);
    areas
}

#[test]
fn an_open_line_keeps_the_closed_profile() {
    let lines = [
        ("loose", [[7.0, 1.0], [9.0, 2.0]]),
        ("from a corner to the outside", [[5.0, 3.0], [7.0, 4.0]]),
        ("from an edge to the outside", [[5.0, 2.0], [7.0, 2.0]]),
        ("from an edge to the inside", [[1.0, 2.0], [3.0, 2.0]]),
        ("inside", [[2.0, 2.0], [3.0, 2.5]]),
        ("through one edge", [[4.0, 2.0], [7.0, 2.0]]),
    ];
    let mut faults = Vec::new();
    for (place, ends) in lines {
        let mut bench = rectangle_and_line(Some(ends));
        let areas = profile_areas(&mut bench);
        let extrude = json!({
            "kind": "extrude", "args": {"sketchIndex": bench.sketch, "distance": "10 mm"}
        });
        let extruded = bench.call(METHOD_FEATURES_ADD, extrude);
        if areas.len() != 1 || (areas[0] - 8.0).abs() > 1.0e-9 || extruded.is_err() {
            faults.push(format!("{place}: areas {areas:?}, extrude {extruded:?}"));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn a_profile_with_a_circle_has_the_exact_area() {
    let mut bench = SketchBench::open();
    bench.add("circle", json!({"points": [[3.0, 3.0]], "radius": "20 mm"}));
    let plain = profile_areas(&mut bench)[0];
    assert!((plain - 4.0 * PI).abs() < 1.0e-9, "{plain}");
    bench.add("circle", json!({"points": [[3.0, 3.0]], "radius": "10 mm"}));
    let areas = profile_areas(&mut bench);
    assert_eq!(areas.len(), 2, "{areas:?}");
    assert!((areas[0] - PI).abs() < 1.0e-9, "{areas:?}");
    assert!((areas[1] - 3.0 * PI).abs() < 1.0e-9, "{areas:?}");
}

#[test]
fn a_line_across_the_rectangle_divides_the_profile() {
    let mut bench = rectangle_and_line(Some([[2.0, 0.0], [2.0, 4.0]]));
    assert_eq!(profile_areas(&mut bench), [2.0, 6.0]);
}

#[test]
fn an_open_chain_alone_has_no_profile() {
    let mut bench = SketchBench::open();
    bench.add("line", json!({"points": [[1.0, 1.0], [5.0, 1.0]]}));
    bench.add("line", json!({"points": [[5.0, 1.0], [5.0, 3.0]]}));
    assert!(profile_areas(&mut bench).is_empty());
    let sketch = bench.sketch;
    let extrude = json!({"kind": "extrude", "args": {"sketchIndex": sketch, "distance": "1 mm"}});
    let refused = bench.call(METHOD_FEATURES_ADD, extrude).unwrap_err();
    assert!(refused.contains("profile gap between"), "{refused}");
}

#[test]
fn region_properties_do_not_use_construction_lines() {
    let mut bench = rectangle_and_line(None);
    let diagonal = json!({"points": [[1.0, 1.0], [5.0, 3.0]], "construction": true});
    bench.add("line", diagonal);
    let request = json!({"sketchIndex": bench.sketch, "profileIndex": 0});
    let region = bench.ok(METHOD_SKETCH_REGION_PROPERTIES, request);
    let near = |actual: &Value, expected: f64| {
        let actual = actual.as_f64().expect("number");
        assert!((actual - expected).abs() < 1.0e-9, "{region}");
    };
    near(&region["area"], 8.0);
    near(&region["perimeter"], 12.0);
    near(&region["centroid"][0], 3.0);
    near(&region["centroid"][1], 2.0);
    // Width 4 and height 2: w h^3 / 12, h w^3 / 12, and no product of inertia.
    near(&region["momentsOfInertia"][0], 8.0 / 3.0);
    near(&region["momentsOfInertia"][1], 32.0 / 3.0);
    near(&region["momentsOfInertia"][2], 0.0);
    let missing = json!({"sketchIndex": bench.sketch, "profileIndex": 1});
    let refused = bench.call(METHOD_SKETCH_REGION_PROPERTIES, missing);
    assert!(refused.unwrap_err().contains("0..1 closed profiles"));
}
