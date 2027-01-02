// SPDX-License-Identifier: GPL-2.0-only
use super::supported::{refused_value, supported_text};
use serde_json::json;

#[test]
fn a_value_outside_the_supported_values_is_given_back() {
    let args = json!({ "flag": true, "count": 1.0, "snap": { "constraint": { "free": true } } });
    assert_eq!(refused_value(&args, "flag", &["false"]), Some(&json!(true)));
    assert_eq!(refused_value(&args, "flag", &["TRUE"]), None);
    assert_eq!(refused_value(&args, "count", &["1"]), None);
    let nested = refused_value(&args, "snap.constraint", &[]);
    assert_eq!(nested, Some(&json!({ "free": true })));
}

#[test]
fn an_absent_or_empty_value_is_the_default() {
    let args = json!({ "text": " ", "list": [], "object": {}, "none": null });
    for path in ["text", "list", "object", "none", "absent", "absent.field"] {
        assert_eq!(refused_value(&args, path, &[]), None, "{path}");
    }
}

#[test]
fn the_sentence_names_the_supported_values() {
    assert!(supported_text(&[]).contains("no value"));
    assert!(supported_text(&["x"]).contains("[\"x\"]"));
}
