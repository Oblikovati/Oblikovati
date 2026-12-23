// SPDX-License-Identifier: GPL-2.0-only
//! A base feature takes the exact body of a transient handle, whatever operation made it.
use crate::{
    combine_and_thin_feature::assert_close,
    host_caller::call,
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::{json::EmptyObject, wire::*};
use serde_json::{Value, json};
use std::f64::consts::PI;

const PATH: &str = "/mem/base.opd";

fn primitive(part: &mut TestPart, args: Value) -> Value {
    call(&part.host(), METHOD_BREP_CREATE_PRIMITIVE, args)["handle"].clone()
}

fn add_base_feature(part: &mut TestPart, handle: &Value, label: &str) {
    let args = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    let added = call(&part.host(), METHOD_FEATURES_ADD, args);
    assert_eq!(
        added["health"].as_str().unwrap_or(""),
        "",
        "{label}: {added}"
    );
}

fn save_and_reopen(part: &mut TestPart) {
    let host = part.host();
    let id = call(&host, METHOD_DOCUMENTS_LIST, json!({}))["documents"][0]["id"].clone();
    let save = json!({"document": id, "newFullDocumentName": PATH});
    call(&host, METHOD_DOCUMENTS_SAVE_AS, save);
    call(
        &host,
        METHOD_DOCUMENTS_CLOSE,
        json!({"id": id, "force": true}),
    );
    let open = json!({"fullDocumentName": PATH, "visible": true});
    call(&host, METHOD_DOCUMENTS_OPEN, open);
}

/// Faces, solid flag, and exact volume (cm³) of the only body.
fn assert_body(part: &mut TestPart, faces: i64, volume: f64, label: &str) {
    let listed = part.client().body().list(&EmptyObject {}).expect("list");
    let bodies = listed.bodies.unwrap_or_default();
    assert_eq!(bodies.len(), 1, "{label}");
    assert_eq!((bodies[0].solid, bodies[0].faces), (true, faces), "{label}");
    assert_close(part.body_volumes_mm3()[0], volume * 1000.0, label);
}

fn assert_survives(mut part: TestPart, handle: &Value, faces: i64, volume: f64, label: &str) {
    add_base_feature(&mut part, handle, label);
    assert_body(&mut part, faces, volume, label);
    save_and_reopen(&mut part);
    assert_body(&mut part, faces, volume, &format!("{label}, reopened"));
}

fn cone(bottom: f64, top: f64) -> Value {
    json!({
        "kind": "cylinderCone", "bottom": [1, 2, 0], "top": [1, 2, 4],
        "bottomRadius": bottom, "topRadius": top
    })
}

#[test]
fn each_primitive_becomes_a_healthy_base_feature() {
    let frustum = 4.0 * PI * (4.0 + 2.0 + 1.0) / 3.0;
    let cases = [
        (
            "block",
            json!({"kind": "block", "min": [0, 0, 0], "max": [2, 3, 4]}),
            6,
            24.0,
        ),
        ("cylinder", cone(2.0, 2.0), 3, 16.0 * PI),
        ("cone, larger at the top", cone(1.0, 2.0), 3, frustum),
        ("cone, smaller at the top", cone(2.0, 1.0), 3, frustum),
        ("cone with an apex", cone(2.0, 0.0), 2, 16.0 * PI / 3.0),
        (
            "sphere",
            json!({"kind": "sphere", "center": [1, 1, 1], "radius": 2}),
            1,
            32.0 * PI / 3.0,
        ),
        (
            "torus",
            json!({
                "kind": "torus", "center": [0, 0, 0], "axis": [0, 1, 1],
                "majorRadius": 3, "minorRadius": 1
            }),
            1,
            6.0 * PI * PI,
        ),
    ];
    for (label, args, faces, volume) in cases {
        let mut part = part_mm();
        let handle = primitive(&mut part, args);
        assert_survives(part, &handle, faces, volume, label);
    }
}

fn boolean(part: &mut TestPart, blank: &Value, tool: &Value, operation: &str) {
    let args = json!({"blankHandle": blank, "tool": {"handle": tool}, "operation": operation});
    call(&part.host(), METHOD_BREP_BOOLEAN, args);
}

#[test]
fn a_boolean_result_and_a_copy_become_base_features() {
    let mut part = part_mm();
    let blank = primitive(
        &mut part,
        json!({"kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]}),
    );
    let tool = primitive(
        &mut part,
        json!({"kind": "block", "min": [1, 1, 1], "max": [3, 3, 3]}),
    );
    boolean(&mut part, &blank, &tool, "union");
    let copy = call(
        &part.host(),
        METHOD_BREP_COPY,
        json!({"source": {"handle": blank}}),
    );
    assert_survives(part, &copy["handle"], 12, 15.0, "copy of a union");
}

#[test]
fn a_cylinder_that_a_boolean_keeps_stays_a_cylinder() {
    let mut part = part_mm();
    let blank = primitive(
        &mut part,
        json!({"kind": "block", "min": [-3, -3, -1], "max": [5, 5, 1]}),
    );
    let tool = primitive(&mut part, cone(1.0, 1.0));
    boolean(&mut part, &blank, &tool, "union");
    add_base_feature(&mut part, &blank, "block and cylinder");
    let host = part.host();
    let bodies = call(&host, METHOD_BODY_LIST, json!({}));
    let keys = bodies["bodies"][0]["faceKeys"].as_array().unwrap().clone();
    let kind = |key: &Value| {
        let args = json!({"bodyIndex": 0, "faceKey": key});
        call(&host, METHOD_BODY_FACE_GEOMETRY, args)["surface"]["kind"].clone()
    };
    let cylinders = keys.iter().filter(|key| kind(key) == "cylinder").count();
    assert_eq!((keys.len(), cylinders), (8, 1));
    drop(host);
    assert_body(&mut part, 8, 128.0 + 3.0 * PI, "block and cylinder");
}

#[test]
fn a_hollow_body_keeps_its_void() {
    let mut part = part_mm();
    let blank = primitive(
        &mut part,
        json!({"kind": "block", "min": [0, 0, 0], "max": [4, 4, 4]}),
    );
    let tool = primitive(
        &mut part,
        json!({"kind": "sphere", "center": [2, 2, 2], "radius": 1}),
    );
    boolean(&mut part, &blank, &tool, "difference");
    assert_survives(part, &blank, 7, 64.0 - 4.0 * PI / 3.0, "hollow block");
}
