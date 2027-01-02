// SPDX-License-Identifier: GPL-2.0-only
//! The AccessKit nodes of the widgets that the window shows: names, values, focus, and the text of
//! a field (#4407).

use accesskit::{Node, NodeId, Rect, Role};

const UI_NODE_BASE: u64 = 1000;
/// Above each possible UI node, thus the numbers of the two kinds never meet.
const TEXT_RUN_BASE: u64 = 1_000_000;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct UiAccessibleNode {
    pub name: String,
    pub role: Role,
    pub bounds: [f64; 4],
    pub enabled: bool,
    pub checked: Option<bool>,
    /// The content of a field or the chosen row of a list.
    pub value: Option<String>,
    /// The widget has the keyboard focus of the window.
    pub focused: bool,
    /// A dialog that stops the rest of the window until the user answers it.
    pub modal: bool,
}

impl UiAccessibleNode {
    /// An enabled node without a state.
    /// Example: `UiAccessibleNode::new("OK", Role::Button, [16.0, 96.0, 96.0, 122.0])`.
    pub(crate) fn new(name: &str, role: Role, bounds: [f64; 4]) -> Self {
        Self {
            name: name.to_owned(),
            role,
            bounds,
            enabled: true,
            checked: None,
            value: None,
            focused: false,
            modal: false,
        }
    }
}

/// The nodes of all widgets. Example: `nodes.extend(ui_tree_nodes(&widgets))`.
pub(crate) fn ui_tree_nodes(
    entries: &[UiAccessibleNode],
) -> impl Iterator<Item = (NodeId, Node)> + '_ {
    let entries = entries.iter().enumerate();
    entries.flat_map(|(index, entry)| ui_entry_nodes(index, entry))
}

/// The widget with the keyboard focus. An open list has it before the window below the list, and
/// the list comes later. Example: `focused_ui_node(&widgets).unwrap_or(WINDOW)`.
pub(crate) fn focused_ui_node(entries: &[UiAccessibleNode]) -> Option<NodeId> {
    entries.iter().rposition(|it| it.focused).map(ui_node_id)
}

/// The number of the widget at `index` in the tree. Example: `ui_node_id(0)` is `NodeId(1000)`.
pub(crate) fn ui_node_id(index: usize) -> NodeId {
    NodeId(UI_NODE_BASE.saturating_add(index as u64))
}

/// The node of a text field has its content in a text run, because AT-SPI on Linux reads text only
/// from runs. A different control has no text interface there, thus its value is its description.
fn ui_entry_nodes(index: usize, entry: &UiAccessibleNode) -> Vec<(NodeId, Node)> {
    let id = ui_node_id(index);
    let mut node = ui_accessible_node(entry);
    let Some(value) = &entry.value else {
        return vec![(id, node)];
    };
    // The value of a caption is its name.
    if entry.role != Role::Label {
        node.set_value(value.as_str());
    }
    if entry.role != Role::TextInput {
        node.set_description(value.as_str());
        return vec![(id, node)];
    }
    let run = NodeId(TEXT_RUN_BASE.saturating_add(index as u64));
    node.set_children(vec![run]);
    vec![(id, node), (run, text_run(value))]
}

fn text_run(value: &str) -> Node {
    let mut run = Node::new(Role::TextRun);
    run.set_value(value);
    let lengths: Vec<u8> = value.chars().map(|c| c.len_utf8() as u8).collect();
    run.set_character_lengths(lengths);
    run
}

fn ui_accessible_node(entry: &UiAccessibleNode) -> Node {
    let mut node = Node::new(entry.role);
    node.set_label(&entry.name);
    if entry.role == Role::Label {
        node.set_value(&entry.name);
    }
    let [x0, y0, x1, y1] = entry.bounds;
    // A row that its list has scrolled away keeps its name, but it has no place on the screen.
    if x1 > x0 && y1 > y0 {
        node.set_bounds(Rect::new(x0, y0, x1, y1));
    }
    apply_node_state(&mut node, entry);
    node
}

fn apply_node_state(node: &mut Node, entry: &UiAccessibleNode) {
    if !entry.enabled {
        node.set_disabled();
    }
    if entry.modal {
        node.set_modal();
    }
    if let Some(checked) = entry.checked {
        node.set_toggled(accesskit::Toggled::from(checked));
        if matches!(entry.role, Role::ListItem | Role::TreeItem | Role::Tab) {
            node.set_selected(checked);
        }
    }
}
