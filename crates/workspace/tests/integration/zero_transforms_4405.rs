// SPDX-License-Identifier: GPL-2.0-only
//! The stored transforms of bodies through undo and redo (#4405).
use crate::{
    host_caller::call,
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

fn add(part: &mut TestPart, kind: &str, args: &Value) {
    let added = call(
        &part.host(),
        METHOD_FEATURES_ADD,
        json!({ "kind": kind, "args": args }),
    );
    assert_eq!(added["healthy"], true, "{added}");
}

fn with_surface() -> TestPart {
    let mut part = part_mm();
    let rows: Vec<Value> = (0..4)
        .map(|y| json!([[0, y, 0], [1, y, 0], [2, y, 0], [3, y, 0]]))
        .collect();
    add(&mut part, "networkSurface", &json!({ "uCurves": rows }));
    part
}

fn only_transform(part: &mut TestPart) -> Value {
    let reply = call(&part.host(), METHOD_OBJECT_TRANSFORMS_GET, json!({}));
    let all = reply["transforms"].as_array().expect("transforms");
    assert_eq!(all.len(), 1, "{reply}");
    all[0].clone()
}

fn assert_x(part: &mut TestPart, expected: f64) {
    let found = only_transform(part);
    let x = found["translation"][0].as_f64().expect("a number");
    assert!((x - expected).abs() < 1.0e-9, "{found}, not {expected}");
}

#[test]
fn undo_gives_the_motion_back_and_redo_removes_it() {
    let mut part = with_surface();
    let shift = json!({ "type": "freeDrag", "x": "20 mm" });
    let moved = json!({ "bodyIndex": 0, "operations": [shift] });
    add(&mut part, "moveBody", &moved);
    assert_x(&mut part, 2.0);
    let key = only_transform(&mut part)["bodyKey"].clone();
    let targets = json!({ "targets": [{ "bodyKey": key }] });
    add(&mut part, "zeroTransforms", &targets);
    assert_x(&mut part, 0.0);
    for (method, x) in [
        (METHOD_TRANSACTION_UNDO, 2.0),
        (METHOD_TRANSACTION_UNDO, 0.0),
        (METHOD_TRANSACTION_REDO, 2.0),
        (METHOD_TRANSACTION_REDO, 0.0),
    ] {
        call(&part.host(), method, json!({}));
        assert_x(&mut part, x);
    }
}

#[test]
fn a_request_for_the_pivots_is_one_undo_step() {
    let mut part = with_surface();
    let key = only_transform(&mut part)["bodyKey"].clone();
    let point = json!(["1 cm", "2 cm", "3 cm"]);
    let args = json!({ "bodyKeys": [key], "operation": "setPivot", "point": point });
    call(&part.host(), METHOD_OBJECT_TRANSFORMS_SET, args);
    for (method, pivot) in [
        (METHOD_OBJECT_TRANSFORMS_GET, [1.0, 2.0, 3.0]),
        (METHOD_TRANSACTION_UNDO, [0.0; 3]),
        (METHOD_TRANSACTION_REDO, [1.0, 2.0, 3.0]),
    ] {
        call(&part.host(), method, json!({}));
        assert_eq!(only_transform(&mut part)["rotatePivot"], json!(pivot));
    }
}
