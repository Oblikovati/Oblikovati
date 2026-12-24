// SPDX-License-Identifier: GPL-2.0-only
//! The notice before a component is suppressed or comes back (#4433). The host keeps the change
//! until the user answers.

use super::frequency_label;
use crate::accessible_controls::AccessibleControls;
use crate::widget_abi::button;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::{ApplicationPrompt, PromptFrequency};

const TITLE: &str = "Suppression";
const NOTICE: &str = "Suppressed components do not participate in the Bill of Materials.";
const PROMPT: ApplicationPrompt = ApplicationPrompt::SuppressComponent;

#[derive(Default)]
pub(crate) struct SuppressionNoticeUi {
    open: bool,
    frequency: PromptFrequency,
}

impl SuppressionNoticeUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if state.suppression_notice && !self.open {
            self.frequency = state.prompts.frequency(PROMPT);
            ui.open_popup(TITLE);
        }
        self.open = state.suppression_notice;
        let popup = ui.modal_popup_config(TITLE);
        let Some(_notice) = popup.always_auto_resize(true).begin_popup() else {
            return;
        };
        if !self.open {
            ui.close_current_popup();
            return;
        }
        crate::accessibility::record_dialog(ui, TITLE);
        ui.plain_text(NOTICE);
        self.frequency_choice(ui);
        if let Some(accepted) = answer(ui) {
            if accepted && self.frequency != state.prompts.frequency(PROMPT) {
                actions.push(GuiShellAction::SetPromptFrequency {
                    prompt: PROMPT,
                    frequency: self.frequency,
                });
            }
            actions.push(GuiShellAction::AnswerSuppression(accepted));
        }
    }

    fn frequency_choice(&mut self, ui: &Ui) {
        let shown = frequency_label(self.frequency);
        let list = ui.begin_combo("##suppression-frequency", shown);
        crate::accessibility::record_list_item(ui, shown, true);
        let Some(_list) = list else {
            return;
        };
        for frequency in PromptFrequency::ALL {
            let row = ui.choice_row_config(frequency_label(frequency));
            if row.selected(frequency == self.frequency).build() {
                self.frequency = frequency;
            }
        }
    }
}

fn answer(ui: &Ui) -> Option<bool> {
    let accepted = button(ui, "OK", [0.; 2]);
    ui.same_line();
    let refused = button(ui, "Cancel", [0.; 2]) || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
    (accepted || refused).then_some(accepted)
}
