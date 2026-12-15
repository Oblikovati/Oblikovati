// SPDX-License-Identifier: GPL-2.0-only
//! Right-click placed-note context menu for Drawing Text Notes.
use super::tool::{PLACED_TEXT_NOTE_MENU, TextNoteTool};
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

impl TextNoteTool {
    pub(super) fn draw_menus(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(name) = self.pending_placed_menu.take() {
            self.selected_note = Some(name);
            ui.open_popup(PLACED_TEXT_NOTE_MENU);
        }
        let Some(_popup) = ui.begin_popup(PLACED_TEXT_NOTE_MENU) else {
            return;
        };
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(name) = self.selected_note.clone() else {
            return;
        };
        let note = state.drawing_documents.get(&doc_id).and_then(|doc| {
            doc.text_notes_on_sheet(doc.active_sheet())
                .into_iter()
                .find(|n| n.name == name)
                .cloned()
        });
        let Some(note) = note else {
            return;
        };

        if crate::accessibility::menu_item(ui, "Edit Text") {
            self.open_edit_existing(doc_id, note.clone());
        }
        if crate::accessibility::menu_item(ui, "Rotate 90 CW") {
            let mut updated = note.clone();
            updated.rotate_cw();
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::UpdateTextNote {
                    drawing: doc_id,
                    text_note: Box::new(updated),
                },
            ));
            self.redraw_frames = 3;
        }
        if crate::accessibility::menu_item(ui, "Rotate 90 CCW") {
            let mut updated = note.clone();
            updated.rotate_ccw();
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::UpdateTextNote {
                    drawing: doc_id,
                    text_note: Box::new(updated),
                },
            ));
            self.redraw_frames = 3;
        }
        ui.separator();
        crate::accessibility::menu_item(ui, "Edit Unit Attributes");
        crate::accessibility::menu_item(ui, "Edit Text Style");
        ui.separator();
        crate::accessibility::menu_item(ui, "Copy");
        if crate::accessibility::menu_item(ui, "Delete") {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::DeleteTextNote {
                    drawing: doc_id,
                    name: note.name.clone(),
                },
            ));
            self.selected_note = None;
            self.redraw_frames = 3;
        }
    }
}
