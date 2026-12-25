// SPDX-License-Identifier: GPL-2.0-only
use super::panel_of;
use crate::a11y::A11yNode;

fn node(role: &str, name: &str, bounds: [i16; 4]) -> A11yNode {
    A11yNode {
        name: name.into(),
        role: role.into(),
        bounds: Some(bounds),
        enabled: true,
        checked: false,
        focused: false,
        value: String::new(),
        modal: false,
    }
}

#[test]
fn the_button_belongs_to_the_smallest_dialog_around_it() {
    let nodes = [
        node("dialog", "Revolution", [0, 0, 300, 600]),
        node("dialog", "Parameters", [50, 50, 200, 200]),
        node("dialog", "Model", [400, 0, 100, 100]),
    ];
    let done = node("button", "Done", [100, 200, 60, 24]);
    assert_eq!(panel_of(&nodes, &done).unwrap().name, "Parameters");
    let loose = node("button", "Done", [700, 700, 60, 24]);
    assert!(panel_of(&nodes, &loose).is_none());
}
