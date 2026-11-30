// SPDX-License-Identifier: GPL-2.0-only
//! Modal dialog for Create Sheet Format from a drawing sheet's context menu.
use crate::{GuiCommandState, GuiDrawingSheetAction, GuiShellAction};
use imgui::Ui;

const TITLE: &str = "Create Sheet Format###drawing-create-sheet-format";

#[derive(Default)]
pub(crate) struct CreateSheetFormatDialog {
    opening: bool,
    open: bool,
    sheet_index: usize,
    format_name: String,
    fit_views_to_sheet: bool,
}

impl CreateSheetFormatDialog {
    pub(crate) fn open(&mut self, _state: &GuiCommandState, sheet_index: usize) {
        self.sheet_index = sheet_index;
        self.format_name.clear();
        self.fit_views_to_sheet = false;
        self.opening = true;
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open || self.opening
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.opening
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if std::mem::take(&mut self.opening) {
            ui.open_popup(TITLE);
            self.open = true;
        }
        crate::application::document_saving::folder_browser::center_dialog(ui, [360., 160.]);
        let Some(_popup) = ui.begin_modal_popup(TITLE) else {
            self.open = false;
            return;
        };
        self.open = true;
        ui.text("Format Name");
        ui.set_next_item_width(-1.0);
        ui.input_text("##sheet-format-name", &mut self.format_name)
            .build();
        ui.spacing();
        ui.checkbox("Fit views to sheet", &mut self.fit_views_to_sheet);
        ui.separator();

        let can_confirm = !self.format_name.trim().is_empty() && state.document.is_some();
        let disabled = ui.begin_disabled(!can_confirm);
        if ui.button_with_size("OK", [88.0, 0.0])
            && let Some(drawing) = state.document
        {
            actions.push(GuiShellAction::DrawingSheet(
                GuiDrawingSheetAction::CreateSheetFormat {
                    drawing,
                    sheet_index: self.sheet_index,
                    name: self.format_name.trim().to_owned(),
                    fit_views_to_sheet: self.fit_views_to_sheet,
                },
            ));
            self.open = false;
            ui.close_current_popup();
        }
        drop(disabled);
        ui.same_line();
        if ui.button_with_size("Cancel", [88.0, 0.0])
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
        {
            self.open = false;
            ui.close_current_popup();
        }
    }
}
