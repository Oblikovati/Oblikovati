// SPDX-License-Identifier: GPL-2.0-only
//! The instructions of Close Loop, before the user selects the curves of the loop (#4430).

use crate::accessible_controls::AccessibleControls;
use crate::declarative::prompt_frequency::WaitingFrequency;
use crate::widget_abi::button;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::ApplicationPrompt;

const TITLE: &str = "Close Loop";
const INSTRUCTIONS: [&str; 2] = [
    "Select connected curves until the loop is closed.",
    "Hold Ctrl and click a selected curve to clear its selection.",
];
const PROMPT: ApplicationPrompt = ApplicationPrompt::CloseLoop;

#[derive(Default)]
pub(crate) struct CloseLoopNoticeUi {
    open: bool,
    frequency: WaitingFrequency,
}

impl CloseLoopNoticeUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.follow_host(ui, state);
        let config = ui.modal_popup_config(TITLE).always_auto_resize(true);
        let Some(_notice) = config.begin_popup() else {
            return;
        };
        if !self.open {
            return ui.close_current_popup();
        }
        self.draw_instructions(ui);
        actions.extend(self.answer(ui, state));
    }

    fn follow_host(&mut self, ui: &Ui, state: &GuiCommandState) {
        if state.close_loop_notice && !self.open {
            self.frequency = WaitingFrequency::of(state, PROMPT);
            ui.open_popup(TITLE);
        }
        self.open = state.close_loop_notice;
    }

    fn draw_instructions(&mut self, ui: &Ui) {
        crate::accessibility::record_dialog(ui, TITLE);
        for line in INSTRUCTIONS {
            ui.plain_text(line);
        }
        self.frequency.draw(ui, PROMPT);
    }

    /// The frequency changes only with OK, and before the answer.
    fn answer(&self, ui: &Ui, state: &GuiCommandState) -> Vec<GuiShellAction> {
        let accepted = button(ui, "OK", [0.; 2]);
        ui.same_line();
        let refused = button(ui, "Cancel", [0.; 2]) || self.frequency.escapes_prompt(ui);
        if !accepted {
            return refused
                .then_some(GuiShellAction::AnswerCloseLoop(false))
                .into_iter()
                .collect();
        }
        let changed = self.frequency.accepted(state, PROMPT).into_iter();
        changed
            .chain([GuiShellAction::AnswerCloseLoop(true)])
            .collect()
    }
}
