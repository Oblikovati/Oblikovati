// SPDX-License-Identifier: GPL-2.0-only
//! A closed rectangle whose width follows a parameter (#4436).
use crate::{
    host_caller::call,
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

fn send(part: &mut TestPart, method: &str, args: Value) -> Value {
    call(&part.host(), method, args)
}

/// Four lines of 20 x 10 mm in centimeters; a line starts where the line before it ends.
fn rectangle(part: &mut TestPart) -> Vec<[Value; 2]> {
    let corners = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0], [0.0, 0.0]];
    let sides = corners.windows(2);
    sides
        .map(|ends| {
            let args = json!({"sketchIndex": 0, "kind": "line", "points": ends});
            let made = send(part, METHOD_SKETCH_ADD_ENTITY, args);
            [0, 1].map(|end| made["pointIds"][end].clone())
        })
        .collect()
}

fn summary(part: &mut TestPart) -> Value {
    send(part, METHOD_SKETCH_LIST, json!({}))["sketches"][0].clone()
}

#[test]
fn a_rectangle_keeps_its_shape_and_its_health_when_its_width_changes() {
    let mut part = part_mm();
    let size = json!({"name": "size", "expression": "20 mm"});
    let _ = send(&mut part, METHOD_PARAMETERS_ADD, size);
    let _ = send(&mut part, METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
    let lines = rectangle(&mut part);
    for index in 0..4 {
        let pair = [&lines[index][1], &lines[(index + 1) % 4][0]];
        let args = json!({"sketchIndex": 0, "kind": "coincident", "entities": pair});
        let _ = send(&mut part, METHOD_SKETCH_ADD_CONSTRAINT, args);
    }
    let width = json!({
        "sketchIndex": 0, "kind": "distance", "entities": lines[0],
        "expression": "size", "orientation": "horizontal"
    });
    let _ = send(&mut part, METHOD_SKETCH_ADD_DIMENSION, width);
    let wide = json!({"name": "size", "expression": "24 mm"});
    let _ = send(&mut part, METHOD_PARAMETERS_SET, wide);
    let found = summary(&mut part);
    assert_eq!(found["healthy"], json!(true), "{found}");
    let status = send(
        &mut part,
        METHOD_SKETCH_CONSTRAINT_STATUS,
        json!({"sketchIndex": 0}),
    );
    assert_eq!(status["redundant"], 0, "{status}");
    let corners = [[0.0, 0.0], [2.4, 0.0], [2.4, 1.0], [0.0, 1.0], [0.0, 0.0]];
    let expected: Vec<_> = corners.windows(2).map(<[_]>::to_vec).collect();
    assert_sides(&sides(&mut part), &expected);
}

fn sides(part: &mut TestPart) -> Vec<Vec<[f64; 2]>> {
    let rows = send(part, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": 0}))["entities"].take();
    let rows: Vec<Value> = serde_json::from_value(rows).expect("entities");
    let lines = rows.into_iter().filter(|row| row["kind"] == "line");
    lines
        .map(|mut row| serde_json::from_value(row["points"].take()).expect("two points"))
        .collect()
}

fn assert_sides(actual: &[Vec<[f64; 2]>], expected: &[Vec<[f64; 2]>]) {
    assert_eq!(actual.len(), expected.len());
    let ends = actual.iter().flatten().zip(expected.iter().flatten());
    for (at, wanted) in ends {
        let miss = (at[0] - wanted[0]).hypot(at[1] - wanted[1]);
        assert!(miss < 1.0e-9, "{actual:?} != {expected:?}");
    }
}

#[test]
fn points_that_are_coincident_already_can_get_the_relation_again() {
    let mut part = part_mm();
    let _ = send(&mut part, METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
    let mut arc = |start: [f64; 2]| {
        let args = json!({"sketchIndex": 0, "kind": "arc", "ccw": true,
            "points": [[start[0] - 1.0, start[1]], start, [start[0] - 1.0, start[1] + 1.0]]});
        send(&mut part, METHOD_SKETCH_ADD_ENTITY, args)["pointIds"][1].clone()
    };
    let [a, b, c] = [[5.0, 5.0], [5.0, 5.0], [5.0, 5.0]].map(&mut arc);
    for pair in [[&a, &b], [&b, &c], [&a, &c], [&b, &a], [&c, &c]] {
        let args = json!({"sketchIndex": 0, "kind": "coincident", "entities": pair});
        let _ = send(&mut part, METHOD_SKETCH_ADD_CONSTRAINT, args);
    }
    assert_eq!(summary(&mut part)["healthy"], true);
    let status = send(
        &mut part,
        METHOD_SKETCH_CONSTRAINT_STATUS,
        json!({"sketchIndex": 0}),
    );
    assert_eq!(status["redundant"], 0, "{status}");
}
