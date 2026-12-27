// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use oblikovati_api::wire::PatchDockableWindowControlsArgs;
use serde_json::{Value, json};

/// The control `before` after the patch `change`.
fn patched(before: &Value, change: &Value) -> Value {
    let mut controls = vec![serde_json::from_value(before.clone()).unwrap()];
    let request = json!({"windowId": "fea", "controls": [change]}).to_string();
    let args: PatchDockableWindowControlsArgs = serde_json::from_str(&request).unwrap();
    let given = GivenFields::read(request.as_bytes()).unwrap();
    patch_controls(&mut controls, &args.controls.unwrap(), &given).unwrap();
    json!(controls[0])
}

fn filled() -> Value {
    json!({
        "id": "c", "kind": 3, "text": "Peak", "value": "p7", "validationText": "too high",
        "progress": 0.5, "min": 2.0, "collapsed": true, "maxLogLines": 9,
    })
}

#[test]
fn an_empty_value_clears_its_field() {
    let change = json!({
        "id": "c", "value": "", "validationText": "", "progress": 0.0, "min": 0,
        "collapsed": false, "maxLogLines": 0,
    });
    let after = patched(&filled(), &change);
    assert_eq!(after, json!({"id": "c", "kind": 3, "text": "Peak"}));
}

#[test]
fn an_omitted_field_and_a_null_stay() {
    let change = json!({"id": "c", "text": "Top", "value": null});
    let mut expected = filled();
    expected["text"] = json!("Top");
    assert_eq!(patched(&filled(), &change), expected);
}

#[test]
fn an_empty_list_clears_the_rows() {
    let rows = json!([{"key": "m1", "cells": ["1"]}]);
    let before = json!({"id": "c", "kind": 14, "tableColumns": ["Mode"], "tableRows": rows});
    let after = patched(&before, &json!({"id": "c", "tableRows": []}));
    assert_eq!(after["tableRows"], Value::Null, "{after}");
    assert_eq!(after["tableColumns"], json!(["Mode"]));
}
