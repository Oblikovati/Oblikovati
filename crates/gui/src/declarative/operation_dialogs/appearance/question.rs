// SPDX-License-Identifier: GPL-2.0-only
//! The question before an edit with open changes ends.

use super::types::{GuiAppearanceAction, GuiSaveAnswer};
use crate::accessible_controls::AccessibleControls;
use crate::widget_abi::button;
use imgui::Ui;

const QUESTION: &str = "Save Edits";

#[derive(Default)]
pub(super) struct SaveQuestion {
    is_open: bool,
}

impl SaveQuestion {
    /// `name` is the appearance with open changes; it is empty when nothing waits.
    pub(super) fn draw(&mut self, ui: &Ui, name: &str, asked: &mut Vec<GuiAppearanceAction>) {
        if !name.is_empty() && !self.is_open {
            ui.open_popup(QUESTION);
        }
        self.is_open = !name.is_empty();
        let Some(_question) = ui.modal_dialog(QUESTION) else {
            return;
        };
        if !self.is_open {
            return ui.close_current_popup();
        }
        ui.plain_text(format!("Do you want to save the edits of \"{name}\"?"));
        if let Some(answer) = answer(ui) {
            asked.push(GuiAppearanceAction::AnswerSave(answer));
        }
    }
}

fn answer(ui: &Ui) -> Option<GuiSaveAnswer> {
    let is_yes = button(ui, "Yes", [70., 0.]);
    ui.same_line();
    let is_no = button(ui, "No", [70., 0.]);
    ui.same_line();
    let is_cancel = button(ui, "Cancel", [70., 0.]);
    if is_yes {
        return Some(GuiSaveAnswer::Yes);
    }
    if is_no {
        return Some(GuiSaveAnswer::No);
    }
    let is_cancel = is_cancel || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
    is_cancel.then_some(GuiSaveAnswer::Cancel)
}
