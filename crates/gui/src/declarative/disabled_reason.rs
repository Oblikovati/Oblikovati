// SPDX-License-Identifier: GPL-2.0-only
//! A disabled button says what the user must do first (#4308).
use crate::accessible_controls::AccessibleControls;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::{ItemHoveredFlags, Ui};

/// Call it immediately after the button; example: `explain(ui, &action, state)`.
pub(crate) fn explain(ui: &Ui, action: &GuiShellAction, state: &GuiCommandState) {
    if !action.dispatchable(state) {
        show(ui, reason(action, state));
    }
}

/// Show `text` when the pointer is on the last button, also when it is disabled.
pub(crate) fn show(ui: &Ui, text: &str) {
    if ui.is_item_hovered_with_flags(ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tip_text(text);
    }
}

pub(crate) fn reason(action: &GuiShellAction, state: &GuiCommandState) -> &'static str {
    match action {
        GuiShellAction::Undo if state.undo_label.is_none() => "There is no change to undo.",
        GuiShellAction::Redo if state.redo_label.is_none() => "There is no change to redo.",
        _ if state.document.is_none() => "Open a document first.",
        _ if state.active_express() => "Load the full document first.",
        _ if state.transaction_open => "Wait until the open group of changes ends.",
        _ if state.authoring == GuiAuthoringContext::Sketch => {
            "Finish the sketch first, or select the sketch items that this command changes."
        }
        _ if state.authoring == GuiAuthoringContext::Part => {
            "Select the items that this command changes, or open a sketch."
        }
        _ => "This command is not for this type of document.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reason_names_the_first_thing_that_blocks_the_command() {
        let command = GuiShellAction::Command("Modify.Hole");
        let mut state = GuiCommandState::default();
        assert_eq!(reason(&command, &state), "Open a document first.");
        assert_eq!(
            reason(&GuiShellAction::Undo, &state),
            "There is no change to undo."
        );
        assert_eq!(
            reason(&GuiShellAction::Redo, &state),
            "There is no change to redo."
        );
        state.document = Some(1);
        let other = reason(&command, &state);
        state.authoring = GuiAuthoringContext::Part;
        let part = reason(&command, &state);
        state.authoring = GuiAuthoringContext::Sketch;
        let sketch = reason(&command, &state);
        assert!(other != part && part != sketch, "{other} {part} {sketch}");
        state.transaction_open = true;
        assert!(reason(&command, &state).contains("group of changes"));
    }
}
