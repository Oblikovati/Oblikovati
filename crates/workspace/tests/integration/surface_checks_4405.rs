// SPDX-License-Identifier: GPL-2.0-only
//! The checks of a model and the patch precision, as an add-in asks for them (#4405).

use crate::{
    host_caller::{call, call_err},
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

/// A part with a flat surface that has two short edges.
fn narrow_part() -> (TestPart, String) {
    let mut part = part_mm();
    let row = |y: f64| json!([[0.0, y, 0.0], [0.005, y, 0.0]]);
    let args = json!({"uCurves": [row(0.0), row(5.0)]});
    let request = json!({"kind": "networkSurface", "args": args});
    call(&part.host(), METHOD_FEATURES_ADD, request);
    let bodies = call(&part.host(), METHOD_BODY_LIST, json!({}));
    let key = bodies["bodies"][0]["key"].as_str().expect("key").to_owned();
    (part, key)
}

fn precision(part: &mut TestPart, request: Value) -> Value {
    call(&part.host(), METHOD_SURFACES_GET_PATCH_PRECISION, request)["surfaces"].clone()
}

#[test]
fn a_request_names_a_part_that_is_not_active_and_one_undo_removes_the_change() {
    let (mut part, key) = narrow_part();
    let first = part.document();
    let second = json!({"type": "part", "name": "Part2"});
    call(&part.host(), METHOD_DOCUMENTS_CREATE, second);
    let active = part.document();
    assert_ne!(active, first);
    let id = first.raw();
    let set = json!({"document": id, "bodyKeys": [key], "u": 4, "v": 2});
    call(&part.host(), METHOD_SURFACES_SET_PATCH_PRECISION, set);
    let row = json!([{"bodyKey": key, "u": 4, "v": 2}]);
    assert_eq!(precision(&mut part, json!({"document": id})), row);
    assert_eq!(
        precision(&mut part, json!({})),
        json!([]),
        "no body is active"
    );
    assert_eq!(part.document(), active);
    part.workspace.undo(first).expect("undo");
    let row = json!([{"bodyKey": key, "u": 1, "v": 1}]);
    assert_eq!(precision(&mut part, json!({"document": id})), row);
}

#[test]
fn a_document_that_is_no_open_part_is_refused() {
    let (mut part, _) = narrow_part();
    for (method, request) in [
        (METHOD_SURFACES_GET_PATCH_PRECISION, json!({"document": 99})),
        (METHOD_ANALYSIS_CHECK_MODEL, json!({"document": 99})),
        (
            METHOD_OBJECT_TRANSFORMS_GET,
            json!({"document": 99, "bodyKeys": []}),
        ),
    ] {
        let cause = call_err(&part.host(), method, request);
        assert!(
            cause.contains("document 99: expected an open part"),
            "{cause}"
        );
    }
}

/// An add-in can select a body with its index or with its key.
#[test]
fn active_means_the_selection_of_the_workspace() {
    let (mut part, key) = narrow_part();
    let mut count = |refs: Value| {
        call(&part.host(), METHOD_MODEL_SELECT, json!({"refs": refs}));
        let request = json!({"objects": "active"});
        call(&part.host(), METHOD_ANALYSIS_CHECK_MODEL, request)["checkedCount"].clone()
    };
    assert_eq!(count(json!([])), 0);
    assert_eq!(count(json!(["body/0"])), 1);
    assert_eq!(count(json!([key])), 1);
    assert_eq!(count(json!([format!("body:{key}")])), 1);
}

/// A request adds, changes, and deletes a locator, each in one step.
#[test]
fn each_change_of_a_locator_is_one_undo_step() {
    let (mut part, key) = narrow_part();
    let id = part.document();
    let request = json!({
        "kind": "patchPrecision", "anchors": [format!("body:{key}")], "name": "lines"
    });
    call(&part.host(), METHOD_LOCATORS_ADD, request);
    let hide = json!({"id": 1, "visible": false});
    call(&part.host(), METHOD_LOCATORS_EDIT, hide);
    call(&part.host(), METHOD_LOCATORS_DELETE, json!({"all": true}));
    let mut states = Vec::new();
    for _ in 0..3 {
        part.workspace.undo(id).expect("undo");
        let all = call(&part.host(), METHOD_LOCATORS_LIST, json!({}));
        let shown = all["locators"].as_array().expect("locators").first();
        states.push(shown.map(|it| it["visible"].clone()));
    }
    assert_eq!(states, [Some(json!(false)), Some(json!(true)), None]);
    let wrong = json!({"kind": "distance", "anchors": []});
    let cause = call_err(&part.host(), METHOD_LOCATORS_ADD, wrong);
    assert!(cause.contains("0 selected items"), "{cause}");
}
