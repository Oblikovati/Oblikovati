// SPDX-License-Identifier: GPL-2.0-only

use super::*;

fn node(name: &str, value: &str) -> A11yNode {
    let json = serde_json::json!({ "name": name, "role": "button", "value": value });
    serde_json::from_value(json).expect("a node")
}

#[test]
fn a_panel_tells_the_selection_that_it_needs() {
    let hint = "curves: expected at least 1 selection(s) (got \"0\")";
    let shown = [node("Curves", "0/1"), node(hint, "")];
    assert_eq!(missing_selection(&shown), Some(hint));
    let shown = [node("Meshes", "1 (min 2)")];
    assert_eq!(missing_selection(&shown), Some("Meshes"));
}

/// An optional field is also empty, but the panel does not need it.
#[test]
fn a_complete_or_optional_selection_is_not_missing() {
    let shown = [
        node("Termination", "0/1"),
        node("Guide Rails", "0 (min 0)"),
        node("Meshes", "2 (min 2)"),
        node("degree: expected at least 1 (got \"0\")", ""),
    ];
    assert_eq!(missing_selection(&shown), None);
}

#[test]
fn only_ok_and_apply_accept_a_panel() {
    assert!(accepts_panel("OK") && accepts_panel("Apply"));
    assert!(accepts_panel("Stitch"));
    assert!(!accepts_panel("Reset") && !accepts_panel("Cancel"));
}
