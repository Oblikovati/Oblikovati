// SPDX-License-Identifier: GPL-2.0-only
//! The buttons for the materials and the projects open their windows (#4429).

use super::*;
use crate::ShellPanelKind;

/// The actions after the user activates `command` as the only button of the toolbar.
fn activated(command: StandardCommand, state: &GuiCommandState) -> Vec<GuiShellAction> {
    let mut toolbar = QuickAccessToolbar::default();
    let selection = toolbar.selection(state);
    for other in STANDARD {
        if selection.shows(other) != (other == command) {
            selection.toggle(other);
        }
    }
    let catalog = CommandCatalog::with_canonical_defaults();
    let mut actions = Vec::new();
    toolbar.activate_tip(0, &catalog, state, &mut actions);
    actions
}

fn part() -> GuiCommandState {
    GuiCommandState {
        document: Some(1),
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        authoring: crate::GuiAuthoringContext::Part,
        ..Default::default()
    }
}

#[test]
fn the_material_browser_button_opens_the_panel_of_the_materials() {
    let actions = activated(StandardCommand::MaterialBrowser, &part());
    let wanted = ShellPanelKind::MaterialAppearanceBrowser.open_action();
    assert_eq!(actions, [wanted]);
}

#[test]
fn the_projects_button_opens_the_panel_of_the_projects() {
    let mut state = part();
    let wanted = ShellPanelKind::Projects.open_action();
    assert_eq!(activated(StandardCommand::Projects, &state), [wanted]);
    state.transaction_open = true;
    assert_eq!(activated(StandardCommand::Projects, &state), []);
}

#[test]
fn a_check_row_opens_and_closes_its_panel_only_when_it_changes() {
    let kind = ShellPanelKind::MaterialAppearanceBrowser;
    assert_eq!(kind.toggled(false, true), Some(kind.open_action()));
    let close = GuiShellAction::RunCommand("Tool.Cancel".into());
    assert_eq!(kind.toggled(true, false), Some(close));
    assert_eq!(kind.toggled(true, true), None);
}
