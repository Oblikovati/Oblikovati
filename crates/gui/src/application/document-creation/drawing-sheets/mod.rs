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
