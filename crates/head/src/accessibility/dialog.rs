// SPDX-License-Identifier: GPL-2.0-only
//! Native semantics for the prompts that protect an application close.
use super::frame::{FrameControl, control_id, frame_button};
use accesskit::{Node, NodeId, Rect, Role};

pub(super) const DIALOG: NodeId = NodeId(5);
pub(super) fn dialog_nodes(prompt: &oblikovati_gui::GuiClosePrompt) -> Vec<(NodeId, Node)> {
    let dialog = dialog_root(prompt);
    let buttons = prompt.buttons.iter().map(dialog_button);
    std::iter::once((DIALOG, dialog)).chain(buttons).collect()
}

fn dialog_root(prompt: &oblikovati_gui::GuiClosePrompt) -> Node {
    let mut dialog = Node::new(Role::Dialog);
    dialog.set_label(prompt.title);
    dialog.set_description(&prompt.message);
    dialog.set_modal();
    let [x0, y0, x1, y1] = prompt.bounds.map(f64::from);
    dialog.set_bounds(Rect::new(x0, y0, x1, y1));
    dialog.set_children(
        prompt
            .buttons
            .iter()
            .map(|button| control_id(FrameControl::Answer(button.choice)))
            .collect::<Vec<_>>(),
    );
    dialog
}

fn dialog_button(button: &oblikovati_gui::GuiClosePromptButton) -> (NodeId, Node) {
    let id = control_id(FrameControl::Answer(button.choice));
    (
        id,
        frame_button(button.label, button.bounds.map(f64::from), true),
    )
}
pub(super) fn focused_dialog_control(prompt: &oblikovati_gui::GuiClosePrompt) -> NodeId {
    prompt
        .buttons
        .iter()
        .find(|button| button.focused)
        .map_or(DIALOG, |button| {
            control_id(FrameControl::Answer(button.choice))
        })
}
