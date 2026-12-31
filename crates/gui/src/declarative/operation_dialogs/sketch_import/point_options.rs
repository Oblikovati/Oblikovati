// SPDX-License-Identifier: GPL-2.0-only
//! File Open Options: what the positions of a workbook become.

use super::GuiPointForm;
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, dialog_buttons,
};
use imgui::Ui;

const WINDOW: &str = "File Open Options";
const FORMS: [(&str, GuiPointForm); 3] = [
    ("Create points", GuiPointForm::Points),
    ("Create lines", GuiPointForm::Lines),
    ("Create spline", GuiPointForm::Spline),
];

/// The accepted form stays for the next import. Cancel forgets only the change in the window.
#[derive(Default)]
pub(super) struct PointOptionsUi {
    accepted: GuiPointForm,
    chosen: GuiPointForm,
    escape: DialogEscape,
}

impl PointOptionsUi {
    pub(super) fn accepted(&self) -> GuiPointForm {
        self.accepted
    }

    /// Draw the button Options and the window that it opens.
    pub(super) fn draw(&mut self, ui: &Ui) {
        if ui.push_button("Options...") {
            self.chosen = self.accepted;
            ui.open_popup(WINDOW);
        }
        let Some(_window) = ui.modal_dialog(WINDOW) else {
            return;
        };
        self.draw_forms(ui);
        let Some(end) = dialog_buttons(ui, "OK", true, false, &mut self.escape) else {
            return;
        };
        if end == DialogEnd::Accepted {
            self.accepted = self.chosen;
        }
        ui.close_current_popup();
    }

    fn draw_forms(&mut self, ui: &Ui) {
        for (label, form) in FORMS {
            if ui.radio_row(label, self.chosen == form) {
                self.chosen = form;
            }
        }
    }
}
