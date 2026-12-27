// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for command enablement rules in [`super`].

use crate::{GuiCommandState, GuiShellAction};
use oblikovati_api::wire::DocumentInfo;

#[test]
fn express_mode_disables_finish_and_simplify_commands() {
    let mut state = GuiCommandState {
        document: Some(1),
        documents: vec![DocumentInfo {
            id: 1,
            name: "Assembly1.oad".into(),
            active: true,
            express: true,
            ..Default::default()
        }],
        ..Default::default()
    };
    assert!(!GuiShellAction::Command("Modify.Finish").enabled(&state));
    assert!(!GuiShellAction::Command("Assembly.Simplify").enabled(&state));
    state.documents[0].express = false;
    assert!(GuiShellAction::Command("Modify.Finish").enabled(&state));
    assert!(GuiShellAction::Command("Assembly.Simplify").enabled(&state));
}
