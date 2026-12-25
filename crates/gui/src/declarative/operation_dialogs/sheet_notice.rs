// SPDX-License-Identifier: GPL-2.0-only
//! A message about the sheet that the user must confirm, for example that a sketch has no closed
//! profile (#4434).

use crate::accessible_controls::AccessibleControls;
use crate::widget_abi::button;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const TITLE: &str = "Drawing View";

#[derive(Default)]
pub(crate) struct SheetNoticeUi {
    open: bool,
}

impl SheetNoticeUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if state.sheet_notice.is_some() && !self.open {
            ui.open_popup(TITLE);
        }
        self.open = state.sheet_notice.is_some();
        let popup = ui.modal_popup_config(TITLE);
        let Some(_notice) = popup.always_auto_resize(true).begin_popup() else {
            return;
        };
        let Some(notice) = &state.sheet_notice else {
            ui.close_current_popup();
            return;
        };
        crate::accessibility::record_dialog(ui, TITLE);
        ui.plain_text(notice);
        if button(ui, "OK", [0.; 2]) || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
            actions.push(GuiShellAction::CloseSheetNotice);
        }
    }
}
