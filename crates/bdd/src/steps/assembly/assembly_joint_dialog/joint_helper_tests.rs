// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the pure Place/Edit Joint BDD helpers (#4302).

use super::{enabled_ok, joint_browser_row, joint_wire::joint_add_method};
use crate::a11y::A11yNode;

fn node(name: &str, enabled: bool) -> A11yNode {
    A11yNode {
        name: name.into(),
        role: "button".into(),
        bounds: Some([0, 0, 10, 10]),
        enabled,
        checked: false,
        focused: false,
        value: String::new(),
        modal: false,
    }
}

#[test]
fn joint_browser_row_prefers_the_listed_order_over_tree_order() {
    let nodes = [
        node("Rigid:1", true),
        node("Slider:1 (Part:1, Part:2)", true),
    ];
    let (prefix, row) = joint_browser_row(&nodes).expect("joint row");
    assert_eq!(
        (prefix, row.name.as_str()),
        ("Slider:1", "Slider:1 (Part:1, Part:2)")
    );
    assert!(joint_browser_row(&[node("Mate:1", true)]).is_none());
}

#[test]
fn enabled_ok_ignores_a_disabled_ok_button() {
    assert!(enabled_ok(&[node("OK", false)]).is_none());
    assert_eq!(
        enabled_ok(&[node("OK", true)]).map(|n| n.enabled),
        Some(true)
    );
}

#[test]
fn joint_add_method_names_the_wire_call_with_rigid_fallback() {
    assert_eq!(joint_add_method("Ball"), "assemblyJoints.addBall");
    assert_eq!(joint_add_method("Automatic"), "assemblyJoints.addRigid");
}
