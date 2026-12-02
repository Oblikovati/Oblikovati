// SPDX-License-Identifier: GPL-2.0-only
//! Transient Open file picker modal launched by 3D Sketch -> Insert -> ACAD.
use crate::application::document_saving::folder_browser::FileTypeList;
use crate::feature_properties::file_picker::FilePickerCore;
use crate::{GuiCommandState, GuiShellAction, GuiSpatialSketchAction, widget_abi};
use imgui::Ui;
use oblikovati_model::document_sketch::DocumentSketchId;

pub(crate) const ACAD_PICKER_TITLE: &str = "Open";

pub(crate) struct AcadImportPicker {
    core: FilePickerCore,
    document: Option<u64>,
    sketch: Option<DocumentSketchId>,
    open: bool,
    show_help: bool,
}

impl Default for AcadImportPicker {
    fn default() -> Self {
        Self {
            core: FilePickerCore::new(FileTypeList::autocad_dwg()),
            document: None,
            sketch: None,
            open: false,
            show_help: false,
        }
    }
}

impl AcadImportPicker {
    pub(crate) fn is_opening(&self) -> bool {
        self.core.is_opening(self.open)
    }

    pub(crate) fn open_picker(&mut self, state: &GuiCommandState) {
        let (Some(document), Some(sketch)) = (state.document, state.active_spatial_sketch) else {
            return;
        };
        self.core.open_documents();
        self.document = Some(document);
        self.sketch = Some(sketch);
        self.show_help = false;
        self.open = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.core.opening = false;
        self.document = None;
        self.sketch = None;
        self.core.file_name.clear();
        self.show_help = false;
    }

    pub(crate) fn synchronize(&mut self, state: &GuiCommandState) {
        if self.open
            && (self.document != state.document || self.sketch != state.active_spatial_sketch)
        {
            self.close();
        }
    }

    pub(crate) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if !self.open {
            return;
        }
        let mut show_help = self.show_help;
        let closed = self
            .core
            .draw_modal(
                ui,
                ACAD_PICKER_TITLE,
                |core, ui, _| {
                    if !core.file_name.trim().is_empty() {
                        ui.close_current_popup();
                        Some(true)
                    } else {
                        None
                    }
                },
                |core, ui, submitted, can_open| {
                    if show_help {
                        ui.text_disabled(
                            "Choose an AutoCAD DWG (*.dwg) drawing to import into the active 3D sketch.",
                        );
                    }
                    ui.dummy([0., 4.]);
                    if widget_abi::button(ui, "Help", [64., 28.]) {
                        show_help = !show_help;
                    }
                    if ui.is_item_hovered() {
                        ui.tooltip_text("Insert ACAD drawing import help");
                    }
                    ui.same_line_with_spacing(0., 12.);
                    let open_clicked = {
                        let _disabled = (!can_open).then(|| ui.begin_disabled(true));
                        (crate::theme::primary_button(ui, "Open", [80., 28.]) || submitted)
                            && can_open
                    };
                    ui.same_line_with_spacing(0., 8.);
                    let cancel_clicked = crate::theme::secondary_button(ui, "Cancel", [80., 28.])
                        || core.escape.pressed(ui);
                    if open_clicked && can_open {
                        if core.browser.enter_highlighted_folder() {
                            return false;
                        }
                        ui.close_current_popup();
                        return true;
                    }
                    if cancel_clicked {
                        ui.close_current_popup();
                        return true;
                    }
                    false
                },
            )
            .unwrap_or(false);
        self.show_help = show_help;
        if closed {
            self.close();
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::CancelInsertAcad,
            ));
        }
    }
}
