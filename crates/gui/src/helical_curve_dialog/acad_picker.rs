// SPDX-License-Identifier: GPL-2.0-only
//! Transient Open file picker modal launched by 3D Sketch -> Insert -> ACAD.
use crate::application::document_saving::file_list::FileRequest;
use crate::application::document_saving::folder_browser::{
    DialogEscape, FileTypeList, FolderBrowser, center_dialog, file_name_field, file_type_field,
};
use crate::application::file_system::NativeFolders;
use crate::{GuiCommandState, GuiShellAction, GuiSpatialSketchAction, widget_abi};
use imgui::Ui;
use oblikovati_model::document_sketch::DocumentSketchId;
use std::path::PathBuf;
use std::rc::Rc;

pub(crate) const ACAD_PICKER_TITLE: &str = "Open";
const PICKER_SIZE: [f32; 2] = [860., 480.];

pub(crate) struct AcadImportPicker {
    browser: FolderBrowser,
    document: Option<u64>,
    sketch: Option<DocumentSketchId>,
    open: bool,
    opening: bool,
    file_name: String,
    types: FileTypeList,
    file_type: usize,
    escape: DialogEscape,
    show_help: bool,
}

impl Default for AcadImportPicker {
    fn default() -> Self {
        let mut browser = FolderBrowser::new(Rc::new(NativeFolders));
        browser.folders_select_first = true;
        Self {
            browser,
            document: None,
            sketch: None,
            open: false,
            opening: false,
            file_name: String::new(),
            types: FileTypeList::autocad_dwg(),
            file_type: 0,
            escape: DialogEscape::default(),
            show_help: false,
        }
    }
}

impl AcadImportPicker {
    pub(crate) fn is_opening(&self) -> bool {
        self.open && (self.opening || self.browser.selection_redraw)
    }

    pub(crate) fn open_picker(&mut self, state: &GuiCommandState) {
        let (Some(document), Some(sketch)) = (state.document, state.active_spatial_sketch) else {
            return;
        };
        if let Some(docs) = documents_folder() {
            self.browser.folder = docs.display().to_string();
        } else {
            self.browser.reset();
        }
        self.document = Some(document);
        self.sketch = Some(sketch);
        self.file_name.clear();
        self.file_type = 0;
        self.show_help = false;
        self.browser.begin_showing();
        self.browser.refresh();
        self.escape = DialogEscape::default();
        self.opening = true;
        self.open = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.opening = false;
        self.document = None;
        self.sketch = None;
        self.file_name.clear();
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
        if std::mem::take(&mut self.opening) {
            ui.open_popup(ACAD_PICKER_TITLE);
        }
        center_dialog(ui, PICKER_SIZE);
        let Some(_modal) = ui.begin_modal_popup(ACAD_PICKER_TITLE) else {
            return;
        };
        let filter = self.types.filter(self.file_type);
        if let Some(picked) = self.browser.controls(ui, "Look in", filter) {
            self.file_name = picked;
        }
        if let FileRequest::Open(file) = self.browser.take_request() {
            self.file_name = file;
            if !self.file_name.trim().is_empty() {
                ui.close_current_popup();
                self.close();
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::CancelInsertAcad,
                ));
                return;
            }
        }
        ui.separator();
        ui.dummy([0., 4.]);
        let submitted = file_name_field(ui, &mut self.file_name);
        file_type_field(ui, &self.types, &mut self.file_type);
        if self.show_help {
            ui.text_disabled(
                "Choose an AutoCAD DWG (*.dwg) drawing to import into the active 3D sketch.",
            );
        }
        let can_open =
            self.browser.highlighted_folder().is_some() || !self.file_name.trim().is_empty();
        ui.dummy([0., 4.]);
        if widget_abi::button(ui, "Help", [64., 28.]) {
            self.show_help = !self.show_help;
        }
        if ui.is_item_hovered() {
            ui.tooltip_text("Insert ACAD drawing import help");
        }
        ui.same_line_with_spacing(0., 12.);
        let open_clicked = {
            let _disabled = (!can_open).then(|| ui.begin_disabled(true));
            (crate::theme::primary_button(ui, "Open", [80., 28.]) || submitted) && can_open
        };
        ui.same_line_with_spacing(0., 8.);
        let cancel_clicked =
            crate::theme::secondary_button(ui, "Cancel", [80., 28.]) || self.escape.pressed(ui);

        if open_clicked && can_open {
            if self.browser.enter_highlighted_folder() {
                return;
            }
            ui.close_current_popup();
            self.close();
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::CancelInsertAcad,
            ));
            return;
        }
        if cancel_clicked {
            ui.close_current_popup();
            self.close();
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::CancelInsertAcad,
            ));
        }
    }
}

fn documents_folder() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let docs = home.join("Documents");
    docs.is_dir().then_some(docs)
}
