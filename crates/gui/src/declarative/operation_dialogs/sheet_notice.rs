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
        let Some(_notice) = ui
            .modal_popup_config(title)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return;
        };
        draw_notice_body(ui, title, state.sheet_notice.as_ref(), actions);
    }
}

fn draw_notice_body(
    ui: &Ui,
    title: &str,
    notice: Option<&crate::GuiSheetNotice>,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(notice) = notice else {
        return ui.close_current_popup();
    };
    crate::accessibility::record_dialog(ui, title);
    ui.plain_text(&notice.text);
    if button(ui, notice.answer, [0.; 2]) || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        actions.push(GuiShellAction::CloseSheetNotice);
    }
}
