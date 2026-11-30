// SPDX-License-Identifier: GPL-2.0-only
//! Transient Insert Model chooser modal for presentation documents.
use crate::application::document_saving::folder_browser::{
    DialogEscape, FileTypeList, FolderBrowser, dialog_buttons, file_name_field, file_type_field,
};
use crate::application::file_system::NativeFolders;
use imgui::Ui;
use std::rc::Rc;

const INSERT: &str = "Insert";

/// Choosing an assembly is real; placing it is not, and the dialog says so instead of pretending.
pub(super) struct InsertDialog {
    browser: FolderBrowser,
    name: String,
    file_type: usize,
    types: FileTypeList,
    escape: DialogEscape,
    pub(super) opening: bool,
}

impl InsertDialog {
    pub(super) fn new() -> Self {
        Self {
            browser: FolderBrowser::new(Rc::new(NativeFolders)),
            name: String::new(),
            file_type: 0,
            types: FileTypeList::assemblies(),
            escape: DialogEscape::default(),
            opening: false,
        }
    }
    pub(super) fn request(&mut self) {
        self.browser.refresh();
        self.name.clear();
        self.opening = true;
    }
    pub(super) fn panel(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.opening) {
            ui.open_popup(INSERT);
        }
        crate::application::document_saving::folder_browser::center_dialog(ui, [640., 480.]);
        let Some(_dialog) = ui.begin_modal_popup(INSERT) else {
            return;
        };
        let filter = self.types.filter(self.file_type);
        if let Some(name) = self.browser.controls(ui, "Look in", filter) {
            self.name = name;
        }
        ui.separator();
        file_name_field(ui, &mut self.name);
        file_type_field(ui, &self.types, &mut self.file_type);
        ui.text_disabled("Inserting a model is not available in this build.");
        if dialog_buttons(ui, "Open", false, false, &mut self.escape).is_some() {
            ui.close_current_popup();
        }
    }
}
