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
        let opening = std::mem::take(&mut self.opening);
        self.open = super::run_sheet_modal(ui, TITLE, [360., 160.], opening, |open| {
            ui.text("Format Name");
            ui.set_next_item_width(-1.0);
            ui.input_text("##sheet-format-name", &mut self.format_name)
                .build();
            crate::accessibility::record_input(ui, "Format Name", true);
            ui.spacing();
            crate::accessibility::checkbox(
                ui,
                "Fit views to sheet",
                &mut self.fit_views_to_sheet,
                true,
            );
            ui.separator();

            let can_confirm = !self.format_name.trim().is_empty() && state.document.is_some();
            super::draw_sheet_modal_footer(ui, can_confirm, open, || {
                if let Some(drawing) = state.document {
                    actions.push(GuiShellAction::DrawingSheet(
                        GuiDrawingSheetAction::CreateSheetFormat {
                            drawing,
                            sheet_index: self.sheet_index,
                            name: self.format_name.trim().to_owned(),
                            fit_views_to_sheet: self.fit_views_to_sheet,
                        },
                    ));
                }
            });
        });
    }
}
