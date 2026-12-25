// SPDX-License-Identifier: GPL-2.0-only
//! The frame of a dialog that stops the rest of the window.

use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::center_dialog;
use imgui::Ui;

/// A modal dialog in the middle of the application.
pub(super) struct ModalFrame<'a> {
    pub title: &'a str,
    pub size: [f32; 2],
    /// The dialog opens in this frame.
    pub is_new: bool,
}

/// Close a dialog that the host took back. A dialog that only stops to draw still holds the mouse.
pub(super) fn withdraw(ui: &Ui, title: &str) {
    if let Some(_dialog) = ui.modal_dialog(title) {
        ui.close_current_popup();
    }
}

impl ModalFrame<'_> {
    /// Draw the contents. A result of the contents closes the dialog.
    pub(super) fn draw<T>(&self, ui: &Ui, contents: impl FnOnce() -> Option<T>) -> Option<T> {
        if self.is_new {
            ui.open_popup(self.title);
        }
        center_dialog(ui, self.size);
        let _dialog = ui.modal_dialog(self.title)?;
        let result = contents()?;
        ui.close_current_popup();
        Some(result)
    }
}
