// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use serde_json::json;

fn node(name: &str, role: &str, checked: bool) -> A11yNode {
    let json = json!({ "name": name, "role": role, "checked": checked, "enabled": true });
    serde_json::from_value(json).expect("a node")
}

#[test]
fn a_radio_group_needs_its_caption_each_option_and_the_default() {
    let options = ["Chord".to_owned(), "Uniform".to_owned()];
    let group = ("Knot Spacing", options.as_slice());
    let shown = [
        node("Knot Spacing", "label", false),
        node("Chord", "radio button", true),
        node("Uniform", "radio button", false),
    ];
    let wrong = |shown: &[A11yNode], default, enabled| {
        radio_difference(shown, group, Some(default), enabled).is_some()
    };
    assert!(!wrong(&shown, "Chord", true));
    assert!(wrong(&shown, "Uniform", true), "another default");
    assert!(wrong(&shown, "Chord", false), "another state");
    assert!(wrong(&shown[1..], "Chord", true), "no caption");
    assert!(wrong(&shown[..2], "Chord", true), "an absent option");
}
