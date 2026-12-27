// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for disabled-command tooltip reasons.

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
