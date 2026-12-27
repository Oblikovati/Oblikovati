// SPDX-License-Identifier: GPL-2.0-only
//! Keyboard key-tip activation for Quick Access Toolbar commands.
use super::standard_commands::{STANDARD, StandardCommand};
use super::{QuickAccessToolbar, catalog_entries, clear_appearance};
use crate::{GuiCommandState, GuiShellAction};
use oblikovati_command_core::CommandCatalog;

impl QuickAccessToolbar {
    pub(crate) fn activate_tip(
        &mut self,
        index: usize,
        catalog: &CommandCatalog,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let selection = self.selection(state).clone();
        let standard: Vec<_> = STANDARD
            .into_iter()
            .filter(|c| selection.shows(*c))
            .collect();
        if index >= standard.len() {
            let offset = index - standard.len();
            return catalog_entries::activate_pinned_tip(
                &selection, offset, catalog, state, actions,
            );
        }
        if let Some(command) = standard.get(index).copied() {
            self.activate_standard_tip(command, state, actions);
        }
    }

    fn activate_standard_tip(
        &mut self,
        command: StandardCommand,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.handle_local_standard_tip(command, state) {
            return;
        }
        if let Some(action) = standard_tip_action(command, state)
            && action.enabled(state)
        {
            actions.push(action);
        }
    }

    fn handle_local_standard_tip(
        &mut self,
        command: StandardCommand,
        state: &GuiCommandState,
    ) -> bool {
        match command {
            StandardCommand::New => self.requests.new_document = true,
            StandardCommand::Open => self.requests.open_document = true,
            StandardCommand::Select
                if GuiShellAction::SetSelectionMode(crate::GuiSelectionMode::All)
                    .enabled(state) =>
            {
                self.open_selection = true;
            }
            StandardCommand::Materials
                if state.authoring == crate::GuiAuthoringContext::Part
                    && !state.transaction_open =>
            {
                self.open_materials = true;
            }
            StandardCommand::Parameters if state.document.is_some() => {
                self.requests.open_parameters = true;
            }
            _ => return false,
        }
        true
    }
}

fn standard_tip_action(
    command: StandardCommand,
    state: &GuiCommandState,
) -> Option<GuiShellAction> {
    match command {
        StandardCommand::Save => Some(GuiShellAction::Save),
        StandardCommand::Undo => Some(GuiShellAction::Undo),
        StandardCommand::Redo => Some(GuiShellAction::Redo),
        StandardCommand::Home => Some(GuiShellAction::ShowHome),
        StandardCommand::Update => Some(GuiShellAction::UpdatePart),
        StandardCommand::IProperties => Some(GuiShellAction::OpenIProperties),
        StandardCommand::Return => Some(crate::declarative::in_place_return::primary_action(state)),
        StandardCommand::ClearAppearance => clear_appearance::action(state),
        StandardCommand::Measure => Some(GuiShellAction::Command("Inspect.Measure")),
        other => standard_panel_tip_action(other, state),
    }
}

fn standard_panel_tip_action(
    command: StandardCommand,
    state: &GuiCommandState,
) -> Option<GuiShellAction> {
    match command {
        StandardCommand::Projects if !state.transaction_open => {
            Some(crate::ShellPanelKind::Projects.open_action())
        }
        StandardCommand::MaterialBrowser if state.authoring == crate::GuiAuthoringContext::Part => {
            Some(crate::ShellPanelKind::MaterialAppearanceBrowser.open_action())
        }
        StandardCommand::AppearanceBrowser => Some(crate::GuiAppearanceAction::OPEN),
        _ => None,
    }
}
