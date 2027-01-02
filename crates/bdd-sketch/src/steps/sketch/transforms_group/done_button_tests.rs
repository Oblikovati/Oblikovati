// SPDX-License-Identifier: GPL-2.0-only
use super::{button_in_panel, panel_of};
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

#[test]
fn close_is_the_button_of_the_panel_and_not_of_the_window() {
    let window = node("button", "Close", [980, 0, 40, 24]);
    let panel = node("dialog", "Sketch Options", [0, 40, 300, 600]);
    let mut nodes = vec![window, panel];
    assert!(button_in_panel(&nodes, "Close", None).is_none());
    nodes.push(node("button", "Close", [100, 600, 60, 24]));
    let (button, name) = button_in_panel(&nodes, "Close", None).expect("Close in the panel");
    assert_eq!(
        (button.bounds, name.as_str()),
        (Some([100, 600, 60, 24]), "Sketch Options")
    );
}

#[test]
fn done_of_parameters_is_not_the_one_of_the_covered_tool() {
    let nodes = [
        node("dialog", "Rotate", [100, 100, 200, 200]),
        node("button", "Done", [150, 250, 60, 24]),
        node("dialog", "Parameters", [0, 0, 700, 500]),
        node("button", "Done", [600, 460, 60, 24]),
    ];
    let (button, _) = button_in_panel(&nodes, "Done", Some("Parameters")).expect("Done");
    assert_eq!(button.bounds, Some([600, 460, 60, 24]));
    assert!(button_in_panel(&nodes, "Done", Some("Move")).is_none());
}
