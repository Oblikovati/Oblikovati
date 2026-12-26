// SPDX-License-Identifier: GPL-2.0-only
//! The nodes that a screen reader gets for the widgets of a window.

use crate::{
    accessibility::frame::FrameSemantics,
    runtime::accessibility_nodes::{UiAccessibleNode, ui_tree_nodes},
};
use accesskit::{Node, NodeId, Rect, Role};

fn nodes_of(entry: UiAccessibleNode) -> Vec<(NodeId, Node)> {
    ui_tree_nodes(&[entry]).collect()
}

/// A screen reader reads the widget that has the keyboard focus (#4404).
#[test]
fn a_widget_with_the_keyboard_focus_has_the_focus_of_the_tree() {
    let row = |name: &str, focused| UiAccessibleNode {
        checked: Some(true),
        focused,
        ..UiAccessibleNode::new(name, Role::MenuItemCheckBox, [0., 0., 80., 20.])
    };
    let mut frame = FrameSemantics {
        title: "Part1".into(),
        maximized: false,
        enabled: true,
        bounds: Some([[1., 2., 3., 4.]; 3]),
        focused: None,
        prompt: None,
        ui_nodes: vec![row("Create", false), row("Modify", true)],
    };
    assert_eq!(frame.tree().focus, NodeId(1001));
    frame.ui_nodes[1].focused = false;
    assert_eq!(frame.tree().focus, NodeId(1));
}

#[test]
fn ui_nodes_publish_deterministically_starting_at_1000() {
    let frame = FrameSemantics {
        title: "Drawing1".into(),
        maximized: false,
        enabled: true,
        bounds: Some([[1., 2., 3., 4.]; 3]),
        focused: None,
        prompt: None,
        ui_nodes: vec![
            UiAccessibleNode::new("Sheet:1", Role::TreeItem, [10., 40., 190., 62.]),
            UiAccessibleNode {
                enabled: false,
                ..UiAccessibleNode::new("OK", Role::Button, [200., 300., 260., 326.])
            },
        ],
    };
    let tree = frame.tree();
    let root_children = tree.nodes[0].1.children();
    assert!(root_children.contains(&NodeId(1000)));
    assert!(root_children.contains(&NodeId(1001)));
    assert_eq!(tree.nodes[4].0, NodeId(1000));
    assert_eq!(tree.nodes[4].1.label(), Some("Sheet:1"));
    assert_eq!(tree.nodes[4].1.role(), Role::TreeItem);
    assert_eq!(
        tree.nodes[4].1.bounds(),
        Some(Rect::new(10., 40., 190., 62.))
    );
    assert_eq!(tree.nodes[5].0, NodeId(1001));
    assert_eq!(tree.nodes[5].1.label(), Some("OK"));
    assert_eq!(tree.nodes[5].1.role(), Role::Button);
}

#[test]
fn a_text_field_gives_its_content_in_a_text_run() {
    let field = |name: &str, role: Role, value: &str| UiAccessibleNode {
        value: Some(value.into()),
        ..UiAccessibleNode::new(name, role, [10., 40., 190., 62.])
    };
    let distance = nodes_of(field("Distance A", Role::TextInput, "8 µm"));
    assert_eq!(distance[0].1.label(), Some("Distance A"));
    assert_eq!(distance[0].1.children(), [distance[1].0]);
    assert_eq!(distance[1].1.value(), Some("8 µm"));
    assert_eq!(distance[1].1.character_lengths(), [1, 1, 2, 1]);
    let list = nodes_of(field("Direction", Role::MenuItem, "Reversed"));
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].1.description(), Some("Reversed"));
}
