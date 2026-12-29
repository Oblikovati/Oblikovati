// SPDX-License-Identifier: GPL-2.0-only
//! A message about the sheet that the user must confirm, for example that a sketch has no closed
//! profile (#4434).

use crate::accessible_controls::AccessibleControls;
use crate::widget_abi::button;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

#[derive(Default)]
pub(crate) struct SheetNoticeUi {
    /// The title of the open message; a second message can have a different one.
    open: Option<&'static str>,
    cog_frequency: oblikovati_command_core::PromptFrequency,
}

impl SheetNoticeUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let asked = state.sheet_notice.as_ref().map(|notice| notice.title);
        if let Some(title) = asked.filter(|_| asked != self.open) {
            ui.open_popup(title);
        }
        let Some(title) = asked.or(self.open) else {
            return;
        };
        self.open = asked;
        let config = ui.modal_popup_config(title).always_auto_resize(true);
        if let Some(_notice) = config.begin_popup() {
            self.draw_notice_body(ui, title, state.sheet_notice.as_ref(), actions);
        }
    }

    fn draw_notice_body(
        &mut self,
        ui: &Ui,
        title: &str,
        notice: Option<&crate::GuiSheetNotice>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(notice) = notice else {
            return ui.close_current_popup();
        };
        crate::declarative::accessible_values::record_modal(ui, title);
        ui.plain_text(&notice.text);
        if notice.title == "Center of Gravity" {
            self.draw_cog_update_controls(ui, actions);
            return;
        }
        if button(ui, notice.answer, [0.; 2]) || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
            actions.push(GuiShellAction::CloseSheetNotice);
        }
    }

    fn draw_cog_update_controls(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        self.draw_cog_frequency_combo(ui);
        if button(ui, "OK", [0.; 2]) {
            actions.push(GuiShellAction::CloseSheetNotice);
            actions.push(GuiShellAction::Command("View.CenterOfGravity.Confirm"));
        }
        ui.same_line();
        if button(ui, "Cancel", [0.; 2]) || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
            actions.push(GuiShellAction::CloseSheetNotice);
        }
    }

    fn draw_cog_frequency_combo(&mut self, ui: &Ui) {
        let shown = self.cog_frequency.label();
        let Some(_list) = ui
            .drop_list("##cog-prompt-frequency", shown)
            .name(shown)
            .open()
        else {
            return;
        };
        for freq in oblikovati_command_core::PromptFrequency::ALL {
            if ui
                .choice_row_config(freq.label())
                .selected(freq == self.cog_frequency)
                .build()
            {
                self.cog_frequency = freq;
            }
        }
    }
}
