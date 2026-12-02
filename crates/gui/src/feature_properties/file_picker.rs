// SPDX-License-Identifier: GPL-2.0-only
//! Shared modal file-picker core built on `FolderBrowser` for Derive, Import, and ACAD pickers.
use crate::application::document_saving::file_list::FileRequest;
use crate::application::document_saving::folder_browser::{
    DialogEscape, FileTypeList, FolderBrowser, center_dialog, file_name_field, file_type_field,
    full_path,
};
use crate::application::file_system::NativeFolders;
use imgui::Ui;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub(crate) const STANDARD_PICKER_SIZE: [f32; 2] = [860., 480.];

pub(crate) struct FilePickerCore {
    pub(crate) browser: FolderBrowser,
    pub(crate) file_name: String,
    pub(crate) types: FileTypeList,
    pub(crate) file_type: usize,
    pub(crate) opening: bool,
    pub(crate) escape: DialogEscape,
}

impl FilePickerCore {
    pub(crate) fn new(types: FileTypeList) -> Self {
        let mut browser = FolderBrowser::new(Rc::new(NativeFolders));
        browser.folders_select_first = true;
        Self {
            browser,
            file_name: String::new(),
            types,
            file_type: 0,
            opening: false,
            escape: DialogEscape::default(),
        }
    }

    pub(crate) fn is_opening(&self, active: bool) -> bool {
        active && (self.opening || self.browser.selection_redraw)
    }

    pub(crate) fn open_in(&mut self, initial_dir: Option<&Path>) {
        if let Some(dir) = initial_dir.filter(|path| path.is_dir()) {
            self.browser.folder = dir.display().to_string();
        }
        self.file_name.clear();
        self.browser.begin_showing();
        self.browser.refresh();
        self.opening = true;
        self.escape = DialogEscape::default();
    }

    pub(crate) fn open_documents(&mut self) {
        if let Some(docs) = documents_folder() {
            self.browser.folder = docs.display().to_string();
        } else {
            self.browser.reset();
        }
        self.file_name.clear();
        self.file_type = 0;
        self.browser.begin_showing();
        self.browser.refresh();
        self.escape = DialogEscape::default();
        self.opening = true;
    }

    pub(crate) fn resolved_path(&self) -> Option<String> {
        let candidate = self.file_name.trim();
        if candidate.is_empty() {
            return None;
        }
        Some(if Path::new(candidate).is_absolute() {
            candidate.to_string()
        } else {
            full_path(&self.browser.folder, candidate)
        })
    }

    /// Render the standard modal frame, folder browser, file-name & file-type fields.
    /// Calls `on_double_click` if a file was double-clicked; otherwise calls `on_footer` with `(submitted, can_open)`.
    pub(crate) fn draw_modal<R>(
        &mut self,
        ui: &Ui,
        title: &str,
        on_double_click: impl FnOnce(&mut Self, &Ui, String) -> Option<R>,
        on_footer: impl FnOnce(&mut Self, &Ui, bool, bool) -> R,
    ) -> Option<R> {
        if std::mem::take(&mut self.opening) {
            ui.open_popup(title);
        }
        center_dialog(ui, STANDARD_PICKER_SIZE);
        let _modal = ui.begin_modal_popup(title)?;
        let filter = self.types.filter(self.file_type);
        if let Some(picked) = self.browser.controls(ui, "Look in", filter) {
            self.file_name = picked;
        }
        if let FileRequest::Open(file) = self.browser.take_request() {
            self.file_name = file.clone();
            if let Some(result) = on_double_click(self, ui, file) {
                return Some(result);
            }
        }
        ui.separator();
        ui.dummy([0., 4.]);
        let submitted = file_name_field(ui, &mut self.file_name);
        file_type_field(ui, &self.types, &mut self.file_type);
        let can_open =
            self.browser.highlighted_folder().is_some() || !self.file_name.trim().is_empty();
        Some(on_footer(self, ui, submitted, can_open))
    }
}

pub(crate) fn documents_folder() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let docs = home.join("Documents");
    docs.is_dir().then_some(docs)
}
