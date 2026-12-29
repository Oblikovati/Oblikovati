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
        if let Some(answer) = self.draw_prompt(ui, name) {
            asked.push(GuiAppearanceAction::AnswerSave(answer));
        }
    }

    /// Draw the Save Edits modal for `name` (empty when closed) and return any chosen answer.
    pub(super) fn draw_prompt(&mut self, ui: &Ui, name: &str) -> Option<GuiSaveAnswer> {
        if !name.is_empty() && !self.is_open {
            ui.open_popup(QUESTION);
        }
        self.is_open = !name.is_empty();
        let _question = ui.modal_dialog(QUESTION)?;
        if !self.is_open {
            ui.close_current_popup();
            return None;
        }
        ui.plain_text(format!("Do you want to save the edits of \"{name}\"?"));
        let chosen = answer(ui);
        if chosen.is_some() {
            ui.close_current_popup();
            self.is_open = false;
        }
        chosen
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
