// SPDX-License-Identifier: GPL-2.0-only
use super::find_widget_by_name;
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
fn a_name_means_the_button_of_the_front_dialog() {
    let nodes = [
        node("button", "Open", [0, 0, 20, 20]),
        node("dialog", "Open", [100, 100, 400, 300]),
        node("label", "Open", [100, 100, 40, 20]),
        node("button", "Open", [300, 350, 60, 20]),
    ];
    let found = find_widget_by_name(&nodes, "Open").unwrap();
    assert_eq!(found.bounds, Some([300, 350, 60, 20]));
}

#[test]
fn a_widget_beside_a_docked_panel_is_not_in_it() {
    let nodes = [
        node("dialog", "Model", [0, 100, 300, 600]),
        node("tree item", "Origin", [10, 120, 80, 20]),
        node("button", "Origin", [500, 10, 40, 40]),
    ];
    let found = find_widget_by_name(&nodes, "Origin").unwrap();
    assert_eq!(found.role, "tree item");
}

#[test]
fn an_open_menu_covers_the_dialog() {
    let nodes = [
        node("menu", "Menu", [5, 5, 100, 60]),
        node("list item", "Delete", [10, 10, 80, 20]),
        node("dialog", "Table", [0, 0, 400, 300]),
        node("button", "Delete", [20, 200, 60, 20]),
    ];
    assert_eq!(
        find_widget_by_name(&nodes, "Delete").unwrap().role,
        "list item"
    );
}

#[test]
fn a_part_of_a_word_is_not_a_name() {
    let nodes = [
        node("button", "Look At", [0, 0, 20, 20]),
        node("tree item", "Extrusion1", [0, 40, 20, 20]),
        node("button", "Browse...", [0, 80, 20, 20]),
    ];
    assert!(find_widget_by_name(&nodes, "OK").is_none());
    assert_eq!(
        find_widget_by_name(&nodes, "extrusion").unwrap().name,
        "Extrusion1"
    );
    assert_eq!(
        find_widget_by_name(&nodes, "Browse").unwrap().name,
        "Browse..."
    );
}

#[test]
fn a_modal_dialog_is_in_front_of_a_panel_that_the_tree_gives_later() {
    let notice = A11yNode {
        modal: true,
        ..node("dialog", "Create Linear Dimension", [600, 400, 180, 90])
    };
    let nodes = [
        notice,
        node("button", "Cancel", [640, 460, 50, 24]),
        node("dialog", "General Dimension", [370, 160, 310, 420]),
        node("button", "Cancel", [475, 545, 50, 24]),
    ];
    let found = find_widget_by_name(&nodes, "Cancel").unwrap();
    assert_eq!(found.bounds, Some([640, 460, 50, 24]));
}

/// The list of a combo box in a modal dialog is open in front of that dialog.
#[test]
fn an_open_menu_covers_a_modal_dialog_too() {
    let dialog = A11yNode {
        modal: true,
        ..node("dialog", "Save As", [0, 0, 400, 300])
    };
    let nodes = [
        dialog,
        node("menu", "Menu", [5, 5, 100, 60]),
        node("list item", "Part", [10, 10, 80, 20]),
        node("button", "Part", [20, 200, 60, 20]),
    ];
    assert_eq!(
        find_widget_by_name(&nodes, "Part").unwrap().role,
        "list item"
    );
}
