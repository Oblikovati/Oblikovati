// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::test_args_fixture::{Fixture, fixture};
use oblikovati_api::wire::{
    METHOD_WORK_AXES_CREATE, METHOD_WORK_AXES_LIST, METHOD_WORK_PLANES_CREATE,
    METHOD_WORK_PLANES_LIST, METHOD_WORK_POINTS_CREATE, METHOD_WORK_POINTS_LIST,
};
use serde_json::Value;

fn edit(part: &mut Fixture, body: Value) -> Result<Value, String> {
    part.request(METHOD_WORK_FEATURES_EDIT, &body)
}

fn create(part: &mut Fixture, method: &str, body: Value) -> String {
    let reply = part.request(method, &body).unwrap();
    reply["ref"].as_str().unwrap().to_owned()
}

fn last(part: &mut Fixture, method: &str, list: &str) -> Value {
    let listed = part.request(method, &json!({})).unwrap();
    listed[list].as_array().unwrap().last().unwrap().clone()
}

fn point(part: &mut Fixture) -> Value {
    last(part, METHOD_WORK_POINTS_LIST, "points")
}

fn axis(part: &mut Fixture) -> Value {
    last(part, METHOD_WORK_AXES_LIST, "axes")
}

fn vector(part: &mut Fixture) -> String {
    let body = json!({ "kind": "line", "origin": [1.0, 0.0, 0.0], "direction": [0.0, 1.0, 0.0],
        "length": "5 cm" });
    create(part, METHOD_WORK_AXES_CREATE, body)
}

#[test]
fn a_plane_gets_a_name_and_shows_it() {
    let mut part = fixture();
    let body = json!({ "kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "1 cm" });
    let plane = create(&mut part, METHOD_WORK_PLANES_CREATE, body);
    let reply = edit(
        &mut part,
        json!({ "ref": plane, "name": "Deck", "showName": true }),
    );
    let reply = reply.unwrap();
    assert_eq!(
        reply,
        json!({ "ref": plane, "name": "Deck", "healthy": true })
    );
    let row = last(&mut part, METHOD_WORK_PLANES_LIST, "planes");
    assert_eq!(
        [&row["name"], &row["showName"]],
        [&json!("Deck"), &json!(true)]
    );
    edit(&mut part, json!({ "ref": plane, "showName": false })).unwrap();
    let row = last(&mut part, METHOD_WORK_PLANES_LIST, "planes");
    assert_eq!(row["name"], "Deck");
    assert!(row.get("showName").is_none(), "{row}");
}

#[test]
fn an_axis_changes_only_the_inputs_of_the_request() {
    let mut part = fixture();
    let axis_ref = vector(&mut part);
    edit(
        &mut part,
        json!({ "ref": axis_ref, "direction": [1.0, 0.0, 0.0] }),
    )
    .unwrap();
    let row = axis(&mut part);
    assert_eq!(row["origin"], json!([1.0, 0.0, 0.0]));
    assert_eq!(row["direction"], json!([1.0, 0.0, 0.0]));
    assert_eq!(row["length"], 5.0);
    let body = json!({ "ref": axis_ref, "origin": [0.0, 2.0, 0.0], "length": "30 mm" });
    edit(&mut part, body).unwrap();
    let row = axis(&mut part);
    assert_eq!(row["origin"], json!([0.0, 2.0, 0.0]));
    assert!(
        (row["length"].as_f64().unwrap() - 3.0).abs() < 1e-12,
        "{row}"
    );
}

#[test]
fn the_length_zero_removes_the_end_and_its_parameter() {
    let mut part = fixture();
    let axis_ref = vector(&mut part);
    let sizes = part.doc.parameters().ids().len();
    edit(&mut part, json!({ "ref": axis_ref, "length": "0" })).unwrap();
    assert!(axis(&mut part).get("length").is_none());
    assert!(part.doc.parameters().ids().len() < sizes);
    edit(&mut part, json!({ "ref": axis_ref, "length": "2 cm" })).unwrap();
    assert_eq!(axis(&mut part)["length"], 2.0);
}

#[test]
fn a_point_moves_on_its_parent_goes_to_another_one_and_becomes_free() {
    let mut part = fixture();
    let line = |number: u64| json!({ "sketchIndex": 0, "entityId": number });
    let body = json!({ "kind": "on-curve", "attachment": line(0), "param": 0.25 });
    let at = create(&mut part, METHOD_WORK_POINTS_CREATE, body);
    edit(&mut part, json!({ "ref": at, "param": 0.5 })).unwrap();
    assert_eq!(point(&mut part)["position"], json!([1.5, 0.0, 0.0]));
    // Without a parameter, the point goes to the place of the new curve that is nearest to it.
    edit(&mut part, json!({ "ref": at, "attachment": line(1) })).unwrap();
    let row = point(&mut part);
    assert_eq!(row["attachment"], line(1));
    assert_eq!(row["position"], json!([2.0, 0.0, 0.0]));
    edit(&mut part, json!({ "ref": at, "at": [3.0, 4.0, 5.0] })).unwrap();
    let row = point(&mut part);
    assert_eq!(row["position"], json!([3.0, 4.0, 5.0]));
    assert!(row.get("attachment").is_none(), "{row}");
    let refused = edit(&mut part, json!({ "ref": at, "param": 0.5 })).unwrap_err();
    assert!(refused.contains("free"), "{refused}");
}

#[test]
fn a_refused_edit_changes_nothing() {
    let mut part = fixture();
    let axis_ref = vector(&mut part);
    let at = create(
        &mut part,
        METHOD_WORK_POINTS_CREATE,
        json!({ "at": [1.0, 2.0, 3.0] }),
    );
    let name = axis(&mut part)["name"].clone();
    for (body, text) in [
        (json!({ "ref": "origin/plane/xy", "name": "A" }), "origin"),
        (json!({ "ref": "axis/99", "name": "A" }), "axis/99"),
        (json!({ "ref": axis_ref, "at": [1.0, 2.0, 3.0] }), "at"),
        (json!({ "ref": at, "length": "1 cm" }), "length"),
        (
            json!({ "ref": at, "at": [0.0, 0.0, 0.0], "name": name }),
            "unique",
        ),
        (json!({ "ref": axis_ref, "length": "-1 cm" }), "length"),
        (
            json!({ "ref": axis_ref, "direction": [0.0, 0.0, 0.0] }),
            "direction",
        ),
    ] {
        let refused = edit(&mut part, body).unwrap_err();
        assert!(refused.contains(text), "{text}: {refused}");
    }
    assert_eq!(point(&mut part)["position"], json!([1.0, 2.0, 3.0]));
    assert_eq!(axis(&mut part)["length"], 5.0);
}

#[test]
fn only_a_located_axis_takes_an_origin() {
    let mut part = fixture();
    let first = create(
        &mut part,
        METHOD_WORK_POINTS_CREATE,
        json!({ "at": [1.0, 0.0, 0.0] }),
    );
    let body = json!({ "kind": "two-points", "refs": ["origin/point/center", first] });
    let axis_ref = create(&mut part, METHOD_WORK_AXES_CREATE, body);
    let refused = edit(
        &mut part,
        json!({ "ref": axis_ref, "origin": [0.0, 0.0, 1.0] }),
    );
    assert!(refused.unwrap_err().contains("line"));
    edit(&mut part, json!({ "ref": axis_ref, "name": "Spine" })).unwrap();
    assert_eq!(axis(&mut part)["name"], "Spine");
}
