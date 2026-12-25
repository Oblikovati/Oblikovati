// SPDX-License-Identifier: GPL-2.0-only
//! Draw built-in quick-access commands using their host actions.
use super::*;
use crate::{ShellPanelKind, accessible_controls::AccessibleControls};

impl QuickAccessToolbar {
    pub(super) fn standard_button(
        &mut self,
        ui: &Ui,
        command: StandardCommand,
        icons: &crate::icons::GuiRibbonIcons,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let label = command.label();
        match command {
            StandardCommand::New => {
                self.requests.new_document |=
                    icons.compact_button(ui, label, crate::icons::IconGlyph::NewPart)
            }
            StandardCommand::Open => {
                self.requests.open_document |=
                    icons.compact_button(ui, label, crate::icons::IconGlyph::Open)
            }
            StandardCommand::Home => {
                if icons.compact_button(ui, label, crate::icons::IconGlyph::Home) {
                    actions.push(GuiShellAction::ShowHome);
                }
            }
            StandardCommand::Projects => {
                let _disabled = ui.begin_disabled(state.transaction_open);
                let action = ShellPanelKind::Projects.open_action();
                let glyph = crate::icons::IconGlyph::Projects;
                compact_action(ui, icons, label, glyph, action, state, actions);
            }
            StandardCommand::Save => {
                crate::chrome::command_control(
                    ui,
                    label,
                    GuiShellAction::Save,
                    state,
                    actions,
                    || icons.compact_button(ui, label, crate::icons::IconGlyph::Save),
                );
                #[cfg(test)]
                {
                    self.test_save_bounds = Some([ui.item_rect_min(), ui.item_rect_max()]);
                }
            }
            StandardCommand::Update => compact_action(
                ui,
                icons,
                label,
                crate::icons::IconGlyph::Update,
                GuiShellAction::UpdatePart,
                state,
                actions,
            ),
            StandardCommand::Select => {
                selection::button(ui, icons, state, actions, &mut self.open_selection)
            }
            StandardCommand::Undo => {
                compact_action(
                    ui,
                    icons,
                    label,
                    crate::icons::IconGlyph::Undo,
                    GuiShellAction::Undo,
                    state,
                    actions,
                );
                self.undo_history(ui, state, actions);
            }
            StandardCommand::Redo => compact_action(
                ui,
                icons,
                label,
                crate::icons::IconGlyph::Redo,
                GuiShellAction::Redo,
                state,
                actions,
            ),
            StandardCommand::MaterialBrowser => {
                let _disabled =
                    ui.begin_disabled(state.authoring != crate::GuiAuthoringContext::Part);
                let action = ShellPanelKind::MaterialAppearanceBrowser.open_action();
                let glyph = crate::icons::IconGlyph::MaterialBrowser;
                compact_action(ui, icons, label, glyph, action, state, actions);
            }
            StandardCommand::Materials => {
                materials::button(ui, icons, state, actions, &mut self.open_materials)
            }
            StandardCommand::AppearanceBrowser => compact_action(
                ui,
                icons,
                label,
                crate::icons::IconGlyph::AppearanceBrowser,
                crate::GuiAppearanceAction::OPEN,
                state,
                actions,
            ),
            StandardCommand::Parameters => {
                let disabled = ui.begin_disabled(state.document.is_none());
                self.requests.open_parameters |=
                    icons.compact_button(ui, label, crate::icons::IconGlyph::Parameters);
                drop(disabled);
            }
            StandardCommand::Print => {
                {
                    let _muted = ui.begin_disabled(true);
                    icons.compact_button(ui, label, crate::icons::IconGlyph::Print);
                }
                if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
                    ui.tip_text(NOT_AVAILABLE);
                }
            }
            StandardCommand::RefineAppearance
            | StandardCommand::AppearanceOverride
            | StandardCommand::AdjustAppearance
            | StandardCommand::DesignDoctor => muted_button(ui, label),
            StandardCommand::ClearAppearance => clear_appearance::button(ui, state, actions),
            StandardCommand::Return => compact_action(
                ui,
                icons,
                label,
                crate::icons::IconGlyph::FinishSketch,
                crate::declarative::in_place_return::primary_action(state),
                state,
                actions,
            ),
            StandardCommand::IProperties => crate::chrome::command_button(
                ui,
                label,
                GuiShellAction::OpenIProperties,
                state,
                [0.; 2],
                actions,
            ),
            StandardCommand::Measure => crate::chrome::command_button(
                ui,
                label,
                GuiShellAction::Command("Inspect.Measure"),
                state,
                [0.; 2],
                actions,
            ),
        }
    }
}

fn compact_action(
    ui: &Ui,
    icons: &crate::icons::GuiRibbonIcons,
    label: &str,
    glyph: crate::icons::IconGlyph,
    action: GuiShellAction,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let disabled = ui.begin_disabled(!action.enabled(state));
    let clicked = icons.compact_button(ui, label, glyph);
    drop(disabled);
    crate::declarative::disabled_reason::explain(ui, &action, state);
    if clicked && action.dispatchable(state) {
        actions.push(action);
    }
}
