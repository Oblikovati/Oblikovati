// SPDX-License-Identifier: GPL-2.0-only
//! Semantic representation of the application window controls (#4064).
use accesskit::{Action, Node, NodeId, Rect, Role, TreeId, TreeInfo, TreeUpdate};

const WINDOW: NodeId = NodeId(1);
const MINIMIZE: NodeId = NodeId(2);
const MAXIMIZE: NodeId = NodeId(3);
const CLOSE: NodeId = NodeId(4);
const FRAME_BUTTONS: [NodeId; 3] = [MINIMIZE, MAXIMIZE, CLOSE];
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FrameControl {
    Minimize,
    Maximize,
    Close,
    Answer(oblikovati_gui::GuiClosePromptChoice),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FrameSemantics {
    pub title: String,
    pub maximized: bool,
    pub enabled: bool,
    /// The buttons of the title bar that the application draws. A window with the title bar of the
    /// desktop has none.
    pub bounds: Option<[[f64; 4]; 3]>,
    pub focused: Option<FrameControl>,
    pub prompt: Option<oblikovati_gui::GuiClosePrompt>,
    pub ui_nodes: Vec<UiAccessibleNode>,
}

impl FrameSemantics {
    pub fn tree(&self) -> TreeUpdate {
        let mut nodes = self.frame_nodes();
        if let Some(prompt) = &self.prompt {
            nodes.extend(super::dialog::dialog_nodes(prompt));
        }
        nodes.extend(self.ui_child_nodes());
        TreeUpdate {
            nodes,
            tree: Some(TreeInfo::new(WINDOW)),
            tree_id: TreeId::ROOT,
            focus: self.focus(),
        }
    }

    /// A prompt has the focus before each other widget, and an open list before the window below it.
    fn focus(&self) -> NodeId {
        if let Some(prompt) = &self.prompt {
            return super::dialog::focused_dialog_control(prompt);
        }
        let widget = || self.ui_nodes.iter().rposition(|it| it.focused);
        let frame = self.focused.map(control_id);
        frame.or_else(|| widget().map(ui_node_id)).unwrap_or(WINDOW)
    }
    fn frame_nodes(&self) -> Vec<(NodeId, Node)> {
        let mut root = Node::new(Role::Window);
        root.set_label(&self.title);
        root.set_children(self.window_children());
        let names = [
            "Minimize",
            if self.maximized {
                "Restore"
            } else {
                "Maximize"
            },
            "Close",
        ];
        let buttons = FRAME_BUTTONS
            .into_iter()
            .zip(names)
            .zip(self.bounds.into_iter().flatten())
            .map(|((id, name), bounds)| (id, frame_button(name, bounds, self.enabled)));
        std::iter::once((WINDOW, root)).chain(buttons).collect()
    }
    fn window_children(&self) -> Vec<NodeId> {
        let mut children = Vec::new();
        if self.bounds.is_some() {
            children.extend(FRAME_BUTTONS);
        }
        if self.prompt.is_some() {
            children.push(super::dialog::DIALOG);
        }
        children.extend((0..self.ui_nodes.len()).map(ui_node_id));
        children
    }
    fn ui_child_nodes(&self) -> impl Iterator<Item = (NodeId, Node)> + '_ {
        self.ui_nodes
            .iter()
            .enumerate()
            .flat_map(|(index, entry)| ui_entry_nodes(index, entry))
    }
}

fn ui_node_id(index: usize) -> NodeId {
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
    node
}

pub(super) fn frame_button(name: &str, bounds: [f64; 4], enabled: bool) -> Node {
    let mut node = Node::new(Role::Button);
    node.set_label(name);
    node.set_bounds(Rect::new(bounds[0], bounds[1], bounds[2], bounds[3]));
    if enabled {
        node.add_action(Action::Click);
        node.add_action(Action::Focus);
    } else {
        node.set_disabled();
    }
    node
}

pub(crate) fn control_id(control: FrameControl) -> NodeId {
    match control {
        FrameControl::Minimize => MINIMIZE,
        FrameControl::Maximize => MAXIMIZE,
        FrameControl::Close => CLOSE,
        FrameControl::Answer(choice) => match choice {
            oblikovati_gui::GuiClosePromptChoice::ContinueSketch => NodeId(6),
            oblikovati_gui::GuiClosePromptChoice::Save => NodeId(7),
            oblikovati_gui::GuiClosePromptChoice::Discard => NodeId(8),
            oblikovati_gui::GuiClosePromptChoice::Cancel => NodeId(9),
        },
    }
}

pub(crate) fn control_for_id(id: NodeId) -> Option<FrameControl> {
    match id {
        MINIMIZE => Some(FrameControl::Minimize),
        MAXIMIZE => Some(FrameControl::Maximize),
        CLOSE => Some(FrameControl::Close),
        NodeId(6) => Some(FrameControl::Answer(
            oblikovati_gui::GuiClosePromptChoice::ContinueSketch,
        )),
        NodeId(7) => Some(FrameControl::Answer(
            oblikovati_gui::GuiClosePromptChoice::Save,
        )),
        NodeId(8) => Some(FrameControl::Answer(
            oblikovati_gui::GuiClosePromptChoice::Discard,
        )),
        NodeId(9) => Some(FrameControl::Answer(
            oblikovati_gui::GuiClosePromptChoice::Cancel,
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guarded_prompt_has_modal_buttons_and_focus() {
        let prompt = oblikovati_gui::GuiClosePrompt {
            title: "Save changes",
            message: "Save changes to Part1 before closing?".into(),
            bounds: [10., 20., 300., 200.],
            buttons: vec![oblikovati_gui::GuiClosePromptButton {
                label: "Cancel",
                choice: oblikovati_gui::GuiClosePromptChoice::Cancel,
                bounds: [50., 60., 100., 80.],
                focused: true,
            }],
        };
        let frame = FrameSemantics {
            title: "Part1".into(),
            maximized: false,
            enabled: false,
            bounds: Some([[1., 2., 3., 4.]; 3]),
            focused: None,
            prompt: Some(prompt),
            ui_nodes: Vec::new(),
        };
        let tree = frame.tree();
        assert_eq!(tree.focus, NodeId(9));
        let dialog = &tree.nodes[4].1;
        assert_eq!(dialog.role(), Role::Dialog);
        assert!(dialog.is_modal());
        assert_eq!(
            dialog.description(),
            Some("Save changes to Part1 before closing?")
        );
        assert_eq!(tree.nodes[5].1.label(), Some("Cancel"));
        assert!(tree.nodes[5].1.supports_action(Action::Click));
        assert!(tree.nodes[1].1.is_disabled());
    }
    /// A screen reader reads the widget that has the keyboard focus (#4404).
    #[test]
    fn a_widget_with_the_keyboard_focus_has_the_focus_of_the_tree() {
        let row = |name: &str, focused| UiAccessibleNode {
            name: name.into(),
            role: Role::MenuItemCheckBox,
            bounds: [0., 0., 80., 20.],
            enabled: true,
            checked: Some(true),
            value: None,
            focused,
            modal: false,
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
        assert_eq!(frame.tree().focus, ui_node_id(1));
        frame.ui_nodes[1].focused = false;
        assert_eq!(frame.tree().focus, WINDOW);
    }
    #[test]
    fn controls_have_names_bounds_actions_and_restored_state() {
        let mut frame = FrameSemantics {
            title: "Part1".into(),
            maximized: false,
            enabled: true,
            bounds: Some([[1., 2., 3., 4.]; 3]),
            focused: Some(FrameControl::Close),
            prompt: None,
            ui_nodes: Vec::new(),
        };
        let tree = frame.tree();
        assert_eq!(tree.focus, CLOSE);
        assert_eq!(tree.nodes[1].1.label(), Some("Minimize"));
        assert_eq!(tree.nodes[2].1.label(), Some("Maximize"));
        assert_eq!(tree.nodes[3].1.label(), Some("Close"));
        assert!(tree.nodes[3].1.supports_action(Action::Click));
        assert!(tree.nodes[3].1.supports_action(Action::Focus));
        assert_eq!(tree.nodes[3].1.bounds(), Some(Rect::new(1., 2., 3., 4.)));
        frame.maximized = true;
        assert_eq!(frame.tree().nodes[2].1.label(), Some("Restore"));
        frame.enabled = false;
        let disabled = frame.tree();
        assert!(disabled.nodes[1].1.is_disabled());
        assert!(!disabled.nodes[1].1.supports_action(Action::Click));
        assert!(!disabled.nodes[1].1.supports_action(Action::Focus));
        assert_eq!(control_for_id(MAXIMIZE), Some(FrameControl::Maximize));
        assert_eq!(control_for_id(NodeId(42)), None);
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
                UiAccessibleNode {
                    name: "Sheet:1".into(),
                    role: Role::TreeItem,
                    bounds: [10., 40., 190., 62.],
                    enabled: true,
                    checked: None,
                    value: None,
                    focused: false,
                    modal: false,
                },
                UiAccessibleNode {
                    name: "OK".into(),
                    role: Role::Button,
                    bounds: [200., 300., 260., 326.],
                    enabled: false,
                    checked: None,
                    value: None,
                    focused: false,
                    modal: false,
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
    /// The desktop draws the title bar of a drawing window, thus its buttons are not ours (#4421).
    #[test]
    fn a_window_with_the_title_bar_of_the_desktop_has_no_frame_buttons() {
        let frame = FrameSemantics {
            title: "Drawing1".into(),
            maximized: false,
            enabled: true,
            bounds: None,
            focused: None,
            prompt: None,
            ui_nodes: Vec::new(),
        };
        let tree = frame.tree();
        assert_eq!(tree.nodes.len(), 1);
        assert_eq!(tree.nodes[0].1.label(), Some("Drawing1"));
        assert!(tree.nodes[0].1.children().is_empty());
    }
    #[test]
    fn a_text_field_gives_its_content_in_a_text_run() {
        let field = |name: &str, role: Role, value: &str| UiAccessibleNode {
            name: name.into(),
            role,
            bounds: [10., 40., 190., 62.],
            enabled: true,
            checked: None,
            value: Some(value.into()),
            focused: false,
            modal: false,
        };
        let distance = ui_entry_nodes(0, &field("Distance A", Role::TextInput, "8 µm"));
        assert_eq!(distance[0].1.label(), Some("Distance A"));
        assert_eq!(distance[0].1.children(), [distance[1].0]);
        assert_eq!(distance[1].1.value(), Some("8 µm"));
        assert_eq!(distance[1].1.character_lengths(), [1, 1, 2, 1]);
        let list = ui_entry_nodes(1, &field("Direction", Role::MenuItem, "Reversed"));
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].1.description(), Some("Reversed"));
    }
}
