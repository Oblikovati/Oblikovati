// SPDX-License-Identifier: GPL-2.0-only
//! The dialog that gives an appearance of the document another name (#4429).

use super::{material_editor::disabled_button, types::GuiAppearanceAction};
use crate::accessible_controls::AccessibleControls;
use imgui::{Key, Ui};
use oblikovati_command_core::AppearanceRow;

const TITLE: &str = "Rename Appearance";
const NAME: &str = "Appearance Name";

/// The appearance that gets another name, and the text of the user.
#[derive(Default)]
pub(super) struct RenameDialog {
    id: Option<String>,
    name: String,
    /// The next frame opens the dialog and gives the keyboard to its field.
    starts: bool,
}

impl RenameDialog {
    /// Example: `self.rename.begin(row)` after a press on Rename in the menu of the row.
    pub(super) fn begin(&mut self, row: &AppearanceRow) {
        self.id = Some(row.id.clone());
        self.name.clone_from(&row.name);
        self.starts = true;
    }

    pub(super) fn draw(&mut self, ui: &Ui, asked: &mut Vec<GuiAppearanceAction>) {
        let starts = std::mem::take(&mut self.starts);
        if starts {
            ui.open_popup(TITLE);
        }
        let Some(_dialog) = ui.modal_dialog(TITLE) else {
            return;
        };
        self.draw_name(ui, starts);
        let Some(is_accepted) = answer(ui, !self.name.trim().is_empty()) else {
            return;
        };
        if let Some(id) = self.id.take().filter(|_| is_accepted) {
            let name = self.name.trim().to_owned();
            asked.push(GuiAppearanceAction::Rename { id, name });
        }
        ui.close_current_popup();
    }

    fn draw_name(&mut self, ui: &Ui, starts: bool) {
        if starts {
            ui.set_keyboard_focus_here();
        }
        ui.input_text("##appearance-name", &mut self.name).build();
        ui.tell_field(NAME, &self.name);
    }
}

/// `true` for OK or Enter, and `false` for Cancel or Escape. An appearance needs a name.
fn answer(ui: &Ui, has_name: bool) -> Option<bool> {
    let is_ok = disabled_button(ui, "OK", has_name);
    ui.same_line();
    let is_cancel = disabled_button(ui, "Cancel", true);
    if is_cancel || ui.is_key_pressed_no_repeat(Key::Escape) {
        return Some(false);
    }
    let enters = has_name && ui.is_key_pressed_no_repeat(Key::Enter);
    (is_ok || enters).then_some(true)
}
