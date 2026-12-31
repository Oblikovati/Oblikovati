// SPDX-License-Identifier: GPL-2.0-only
//! Import Destination Options: the unit of a drawing and the constraints of its curves.

use super::{GuiDrawingImport, GuiSketchImportAction as Ask};
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, dialog_buttons,
};
use imgui::Ui;

const WINDOW: &str = "Import Destination Options";
const UNITS: [&str; 5] = ["mm", "cm", "m", "in", "ft"];

/// The unit stays for the next drawing. The conversion options start clear each time.
#[derive(Default)]
pub(super) struct DrawingOptionsUi {
    is_open: bool,
    unit: usize,
    specifies_unit: bool,
    options: GuiDrawingImport,
    escape: DialogEscape,
}

impl DrawingOptionsUi {
    fn follow(&mut self, ui: &Ui, is_wanted: bool) {
        if is_wanted && !self.is_open {
            self.options = GuiDrawingImport::default();
            self.specifies_unit = false;
            ui.open_popup(WINDOW);
        }
        self.is_open = is_wanted;
    }

    /// Draw the window while `found` has a value: the unit that the file has, or nothing for a file
    /// without a unit. `message` draws above it.
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        found: Option<Option<&'static str>>,
        message: impl FnOnce(&Ui),
    ) -> Option<Ask> {
        self.follow(ui, found.is_some());
        let _window = ui.modal_dialog(WINDOW)?;
        let Some(found) = found else {
            ui.close_current_popup();
            return None;
        };
        self.draw_units(ui, found);
        ui.separator();
        self.draw_conversion(ui);
        message(ui);
        self.answer(ui)
    }

    fn answer(&mut self, ui: &Ui) -> Option<Ask> {
        let end = dialog_buttons(ui, "Finish", true, false, &mut self.escape)?;
        Some(match end {
            DialogEnd::Accepted => Ask::ImportDrawing(self.accepted()),
            DialogEnd::Cancelled => Ask::Cancel,
        })
    }

    fn accepted(&self) -> GuiDrawingImport {
        GuiDrawingImport {
            unit: self.specifies_unit.then_some(UNITS[self.unit]),
            ..self.options
        }
    }

    fn draw_units(&mut self, ui: &Ui, found: Option<&str>) {
        let unit = found.unwrap_or("none, the unit of the document");
        let detected = format!("Detected Units ({unit})");
        if ui.radio_row(detected, !self.specifies_unit) {
            self.specifies_unit = false;
        }
        if ui.radio_row("Specify Units", self.specifies_unit) {
            self.specifies_unit = true;
        }
        let _disabled = ui.begin_disabled(!self.specifies_unit);
        ui.drop_list("##drawing-unit", UNITS[self.unit])
            .name("Units")
            .enabled(self.specifies_unit)
            .choose(&mut self.unit, &UNITS);
    }

    /// The geometric constraints need joined ends, and they replace those of the file.
    fn draw_conversion(&mut self, ui: &Ui) {
        let options = &mut self.options;
        if ui.check_row("Constrain End Points", &mut options.joins_ends) {
            options.relates_curves = false;
            options.parametric = false;
        }
        let joins = options.joins_ends;
        let relates = ("Apply geometric constraints", &mut options.relates_curves);
        let parametric = ("Import parametric constraints", &mut options.parametric);
        for ((label, value), enabled) in [(relates, joins), (parametric, !joins)] {
            let _disabled = ui.begin_disabled(!enabled);
            ui.check_row(label, value);
        }
    }
}
