// SPDX-License-Identifier: GPL-2.0-only
//! The page Sketch of the Application Options. It keeps the edits until the user applies them.

use crate::accessible_controls::AccessibleControls;
use crate::declarative::{ShellPanelKind, sketch_application_switches};
use crate::hud_settings_ui::HudSettings;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::SketchApplicationOptions;

const SETTINGS_BUTTON: [f32; 2] = [160., 28.];

#[derive(Default)]
pub(crate) struct SketchOptionsDraft {
    original: Option<SketchApplicationOptions>,
    edited: Option<SketchApplicationOptions>,
    hud: HudSettings,
    /// Escape was for the window HUD Settings in the last frame.
    escape_is_used: bool,
}

impl SketchOptionsDraft {
    /// Without an edit of the user, the page follows the options that are in effect.
    fn synchronize(&mut self, accepted: &SketchApplicationOptions) {
        if self.original == self.edited || self.edited.as_ref() == Some(accepted) {
            self.original = Some(accepted.clone());
            self.edited = Some(accepted.clone());
        }
    }

    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    pub(crate) fn has_changes(&self, state: &GuiCommandState) -> bool {
        self.edited.is_some() && self.edited != state.sketch_options
    }

    /// A different window changed the options after the start of the edit.
    pub(crate) fn has_conflict(&self, state: &GuiCommandState) -> bool {
        self.original.is_some() && self.has_changes(state) && self.original != state.sketch_options
    }

    pub(crate) fn apply(&self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if self.has_changes(state) && !self.has_conflict(state) {
            let edited = self.edited.clone();
            actions.extend(edited.map(GuiShellAction::SetSketchOptions));
        }
    }

    fn draw_switches(&mut self, ui: &Ui) {
        let Some(edited) = &mut self.edited else {
            return;
        };
        for (_, label, value) in sketch_application_switches() {
            ui.check_row(label, value(edited));
        }
    }

    /// The accepted HUD Settings are an edit of the page, thus Apply sends them.
    fn draw_hud_settings(&mut self, ui: &Ui) {
        let Some(edited) = &mut self.edited else {
            return;
        };
        if crate::theme::secondary_button(ui, "HUD Settings", SETTINGS_BUTTON) {
            self.hud.open(edited);
        }
        self.escape_is_used = self.hud.draw(ui, edited);
    }

    /// Escape closed HUD Settings, or it is still down after that.
    pub(crate) fn takes_escape(&mut self) -> bool {
        self.hud.takes_escape()
    }

    pub(crate) fn escape_is_used(&self) -> bool {
        self.escape_is_used
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(accepted) = &state.sketch_options else {
            return self.clear();
        };
        self.synchronize(accepted);
        self.draw_switches(ui);
        if self.has_conflict(state) {
            let text = "Sketch options changed. Cancel and reopen before applying.";
            ui.colored_text(crate::theme::error_accent(ui), text);
        }
        self.draw_hud_settings(ui);
        ui.same_line_with_spacing(0., 6.);
        draw_constraint_settings(ui, actions);
    }
}

fn draw_constraint_settings(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    if crate::theme::secondary_button(ui, "Constraint Settings", SETTINGS_BUTTON) {
        let panel = ShellPanelKind::ConstraintSettings.command_id();
        actions.push(GuiShellAction::Command(panel));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(axes_visible: bool) -> GuiCommandState {
        let options = SketchApplicationOptions {
            axes_visible,
            ..Default::default()
        };
        GuiCommandState {
            sketch_options: Some(options),
            ..Default::default()
        }
    }

    fn edited(state: &GuiCommandState) -> SketchOptionsDraft {
        let mut draft = SketchOptionsDraft::default();
        draft.synchronize(state.sketch_options.as_ref().expect("options"));
        let options = draft.edited.as_mut().expect("an open page");
        options.snap_to_grid = !options.snap_to_grid;
        draft
    }

    #[test]
    fn only_an_edit_is_sent_to_the_host() {
        let state = state(true);
        let mut draft = SketchOptionsDraft::default();
        draft.synchronize(state.sketch_options.as_ref().expect("options"));
        let mut actions = Vec::new();
        draft.apply(&state, &mut actions);
        assert_eq!(actions, []);
        let draft = edited(&state);
        draft.apply(&state, &mut actions);
        let wanted = draft.edited.clone().expect("options");
        assert_eq!(actions, [GuiShellAction::SetSketchOptions(wanted)]);
    }

    #[test]
    fn an_edit_does_not_replace_a_later_change_of_a_different_window() {
        let draft = edited(&state(true));
        let later = state(false);
        assert!(draft.has_conflict(&later));
        let mut actions = Vec::new();
        draft.apply(&later, &mut actions);
        assert_eq!(actions, []);
    }

    #[test]
    fn a_page_without_an_edit_shows_the_later_change() {
        let mut draft = SketchOptionsDraft::default();
        for axes in [true, false] {
            let state = state(axes);
            draft.synchronize(state.sketch_options.as_ref().expect("options"));
            assert_eq!(draft.edited, state.sketch_options);
            assert!(!draft.has_changes(&state));
        }
    }
}
