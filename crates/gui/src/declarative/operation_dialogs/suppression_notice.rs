// SPDX-License-Identifier: GPL-2.0-only
//! The notice before a component is suppressed or comes back (#4433). The host keeps the change
//! until the user answers.

use crate::accessible_controls::AccessibleControls;
use crate::declarative::prompt_frequency::WaitingFrequency;
use crate::widget_abi::button;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::ApplicationPrompt;

const TITLE: &str = "Suppression";
const NOTICE: &str = "Suppressed components do not participate in the Bill of Materials.";
const PROMPT: ApplicationPrompt = ApplicationPrompt::SuppressComponent;

#[derive(Default)]
pub(crate) struct SuppressionNoticeUi {
    open: bool,
    frequency: WaitingFrequency,
}

impl SuppressionNoticeUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if state.suppression_notice && !self.open {
            self.frequency = WaitingFrequency::of(state, PROMPT);
            ui.open_popup(TITLE);
        }
        self.open = state.suppression_notice;
        let config = ui.modal_popup_config(TITLE).always_auto_resize(true);
        let Some(_notice) = config.begin_popup() else {
            return;
        };
        if !self.open {
            return ui.close_current_popup();
        }
        self.draw_notice_body(ui, state, actions);
    }

    fn draw_notice_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        crate::accessibility::record_dialog(ui, TITLE);
        ui.plain_text(NOTICE);
        self.frequency.draw(ui, PROMPT);
        if let Some(accepted) = answer(ui) {
            let changed = self.frequency.accepted(state, PROMPT);
            actions.extend(changed.filter(|_| accepted));
            actions.push(GuiShellAction::AnswerSuppression(accepted));
        }
    }
}

fn answer(ui: &Ui) -> Option<bool> {
    let accepted = button(ui, "OK", [0.; 2]);
    ui.same_line();
    let refused = button(ui, "Cancel", [0.; 2]) || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
    (accepted || refused).then_some(accepted)
}
