// SPDX-License-Identifier: GPL-2.0-only
//! Drawing sheet modal dialogs (Edit Sheet, Create Sheet Format) and sheet navigation shortcuts.
#[path = "create_format_dialog.rs"]
pub(crate) mod create_format_dialog;
#[path = "edit_sheet_dialog.rs"]
pub(crate) mod edit_sheet_dialog;
#[path = "size_catalog.rs"]
mod size_catalog;

use crate::{GuiCommandState, GuiDrawingSheetAction, GuiShellAction};
use imgui::{Key, Ui};
use oblikovati_api::types::DOCUMENT_DRAWING;

/// Owns the Edit Sheet and Create Sheet Format modal dialogs for the drawing workspace.
#[derive(Default)]
pub(crate) struct DrawingSheetDialogs {
    pub(crate) edit_sheet: edit_sheet_dialog::EditSheetDialog,
    pub(crate) create_format: create_format_dialog::CreateSheetFormatDialog,
}

impl DrawingSheetDialogs {
    pub(crate) fn open_edit(&mut self, state: &GuiCommandState, sheet_index: usize) {
        self.edit_sheet.open(state, sheet_index);
    }

    pub(crate) fn open_create_format(&mut self, state: &GuiCommandState, sheet_index: usize) {
        self.create_format.open(state, sheet_index);
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.edit_sheet.needs_frame() || self.create_format.needs_frame()
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.edit_sheet.panel(ui, state, actions);
        self.create_format.panel(ui, state, actions);
        if state.document_type == Some(DOCUMENT_DRAWING)
            && !self.edit_sheet.is_open()
            && !self.create_format.is_open()
        {
            handle_sheet_shortcuts(ui, state, actions);
        }
    }
}

fn handle_sheet_shortcuts(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    if ui.io().want_text_input || !ui.io().key_ctrl || ui.io().key_alt {
        return;
    }
    let Some(drawing) = state.document else {
        return;
    };
    let Some(doc) = state.drawing_documents.get(&drawing) else {
        return;
    };
    if ui.is_key_pressed_no_repeat(Key::PageDown) && doc.active_sheet() + 1 < doc.sheets().len() {
        actions.push(GuiShellAction::DrawingSheet(
            GuiDrawingSheetAction::NextSheet { drawing },
        ));
    } else if ui.is_key_pressed_no_repeat(Key::PageUp) && doc.active_sheet() > 0 {
        actions.push(GuiShellAction::DrawingSheet(
            GuiDrawingSheetAction::PreviousSheet { drawing },
        ));
    }
}

pub(super) fn run_sheet_modal(
    ui: &imgui::Ui,
    title: &str,
    size: [f32; 2],
    opening: bool,
    body: impl FnOnce(&mut bool),
) -> bool {
    if opening {
        ui.open_popup(title);
    }
    crate::application::document_saving::folder_browser::center_dialog(ui, size);
    let Some(_popup) = ui.begin_modal_popup(title) else {
        return false;
    };
    crate::accessibility::record_dialog(ui, title);
    let mut open = true;
    body(&mut open);
    open
}

pub(super) fn draw_sheet_modal_footer(
    ui: &imgui::Ui,
    can_confirm: bool,
    open: &mut bool,
    on_confirm: impl FnOnce(),
) {
    let disabled = ui.begin_disabled(!can_confirm);
    let ok_clicked = ui.button_with_size("OK", [88.0, 0.0]);
    crate::accessibility::record_button(ui, "OK", can_confirm);
    if ok_clicked {
        on_confirm();
        *open = false;
        ui.close_current_popup();
    }
    drop(disabled);
    ui.same_line();
    let cancel_clicked = ui.button_with_size("Cancel", [88.0, 0.0]);
    crate::accessibility::record_button(ui, "Cancel", true);
    if cancel_clicked || ui.is_key_pressed_no_repeat(Key::Escape) {
        *open = false;
        ui.close_current_popup();
    }
}
