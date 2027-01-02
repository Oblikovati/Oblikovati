// SPDX-License-Identifier: GPL-2.0-only
use super::WireRequest;
use serde_json::{Value, json};

#[test]
fn more_arguments_come_to_the_arguments_of_a_request() {
    let request = WireRequest::new("workAxes.create", &json!({"kind": "line", "name": ""}));
    let named = request.unwrap().with([("name", json!("vec1"))]).unwrap();
    let body: Value = serde_json::from_slice(&named.body).unwrap();
    assert_eq!(body, json!({"kind": "line", "name": "vec1"}));
}

#[test]
fn a_request_without_an_object_takes_no_argument() {
    let request = WireRequest::new("workAxes.create", &json!([1])).unwrap();
    let error = request.with([("name", json!("vec1"))]).unwrap_err();
    assert!(error.contains("workAxes.create"), "{error}");
}
