// SPDX-License-Identifier: GPL-2.0-only
//! File Open Options: what the positions of a workbook become.

use super::GuiPointForm;
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, dialog_buttons,
};
use imgui::Ui;

const WINDOW: &str = "File Open Options";
const HELP: &str = "The positions become separate points, lines from each point to the next one, or one spline through all points.";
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
    shows_help: bool,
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
            self.shows_help = false;
            ui.open_popup(WINDOW);
        }
        let Some(_window) = ui.modal_dialog(WINDOW) else {
            return;
        };
        self.draw_forms(ui);
        self.draw_help(ui);
        let Some(end) = dialog_buttons(ui, "OK", true, false, &mut self.escape) else {
            return;
        };
        if end == DialogEnd::Accepted {
            self.accepted = self.chosen;
        }
        ui.close_current_popup();
    }

    fn draw_help(&mut self, ui: &Ui) {
        self.shows_help ^= ui.sign_button("?##form-help", "Help", [0.0; 2]);
        if self.shows_help {
            ui.plain_text_wrapped(HELP);
        }
    }

    fn draw_forms(&mut self, ui: &Ui) {
        for (label, form) in FORMS {
            if ui.radio_row(label, self.chosen == form) {
                self.chosen = form;
            }
        }
    }
}
