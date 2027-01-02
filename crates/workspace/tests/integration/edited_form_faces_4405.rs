// SPDX-License-Identifier: GPL-2.0-only
//! A surface tool on a face of a form reads the face that the body has under this key (#4405).

use crate::{
    host_caller::call,
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

fn added(part: &mut TestPart, kind: &str, args: Value) -> Value {
    let args = json!({"kind": kind, "args": args});
    let reply = call(&part.host(), METHOD_FEATURES_ADD, args);
    assert_eq!(reply["healthy"], true, "{reply}");
    reply
}

fn face_keys(part: &mut TestPart, body: usize) -> Vec<Value> {
    let bodies = call(&part.host(), METHOD_BODY_LIST, json!({}));
    bodies["bodies"][body]["faceKeys"]
        .as_array()
        .unwrap()
        .clone()
}

/// The control points at the four corners of a face, in rows of equal length.
fn corners(part: &mut TestPart, key: &Value) -> Vec<[f64; 3]> {
    let face = json!({"bodyIndex": 0, "faceKey": key, "asNurbs": true});
    let face = call(&part.host(), METHOD_BODY_FACE_GEOMETRY, face);
    let poles: Vec<[f64; 3]> =
        serde_json::from_value(face["surface"]["bspline"]["poles"].clone()).unwrap();
    let row = face["surface"]["bspline"]["polesV"].as_u64().unwrap() as usize;
    let last = poles.len() - 1;
    [0, row - 1, last + 1 - row, last]
        .map(|at| poles[at])
        .to_vec()
}

/// Rebuild the last face of a 6 cm x 5 cm sheet after `change`, and compare the corners.
fn assert_rebuild_reads_the_last_face(change: &str, mut args: Value, faces: usize) {
    let mut part = part_mm();
    let size = json!({"sizeX": "6 cm", "sizeY": "5 cm"});
    let form = added(&mut part, featureargs::KIND_FREEFORM_PLANE, size)["id"].take();
    args["id"] = form.clone();
    call(&part.host(), change, args);
    let keys = face_keys(&mut part, 0);
    assert_eq!(keys.len(), faces, "{change}");
    let last = keys.last().unwrap();
    let before = corners(&mut part, last);
    let rebuild = json!({
        "targetFeatureId": form, "targetFaceKey": last,
        "degreeU": 3, "degreeV": 3, "spansU": 1, "spansV": 1,
    });
    added(&mut part, featureargs::KIND_REBUILD_SURFACE, rebuild);
    let rebuilt = face_keys(&mut part, 0);
    assert_eq!(rebuilt.len(), 1, "{change}");
    let after = corners(&mut part, &rebuilt[0]);
    for (before, after) in before.iter().flatten().zip(after.iter().flatten()) {
        assert!((before - after).abs() < 1e-6, "{change}: {before} {after}");
    }
}

#[test]
fn a_tool_reads_the_face_after_a_vertex_moved() {
    let moved = json!({"vertices": [8], "translation": [1.0, 0.5, 2.0]});
    assert_rebuild_reads_the_last_face(METHOD_FREEFORM_MOVE_VERTICES, moved, 4);
}

#[test]
fn a_tool_reads_the_face_of_a_form_that_is_divided_more() {
    assert_rebuild_reads_the_last_face(METHOD_FREEFORM_SET_LEVEL, json!({"level": 2}), 64);
}
