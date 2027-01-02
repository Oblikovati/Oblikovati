// SPDX-License-Identifier: GPL-2.0-only
//! The window that selects one file for a command of the open sketch (#4430).

use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, FileTypeList, FolderBrowser, center_dialog, dialog_buttons,
    file_name_field, file_type_field, full_path,
};
use crate::application::file_system::NativeFolders;
use imgui::Ui;
use std::rc::Rc;

const SIZE: [f32; 2] = [760., 500.];
/// The height of one row of options.
const ROW: f32 = 26.;

/// How the user left the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum FileChoice {
    /// The complete path of the file.
    Opened(String),
    Cancelled,
}

/// The window starts again each time, thus the name is empty. It closes when the host tells it.
pub(super) struct FileChooser {
    title: &'static str,
    types: fn() -> FileTypeList,
    open: Option<OpenChooser>,
    /// The folder of the last opened file.
    folder: Option<String>,
    size: [f32; 2],
}

struct OpenChooser {
    browser: FolderBrowser,
    name: String,
    types: FileTypeList,
    file_type: usize,
    escape: DialogEscape,
}

impl OpenChooser {
    fn new(types: FileTypeList, folder: Option<&String>) -> Self {
        let mut browser = FolderBrowser::new(Rc::new(NativeFolders));
        if let Some(folder) = folder {
            browser.folder.clone_from(folder);
        }
        browser.refresh();
        Self {
            browser,
            name: String::new(),
            types,
            file_type: 0,
            escape: DialogEscape::default(),
        }
    }

    fn contents(&mut self, ui: &Ui, options: impl FnOnce(&Ui)) -> Option<FileChoice> {
        let filter = self.types.filter(self.file_type);
        if let Some(name) = self.browser.controls(ui, "Look in", filter) {
            self.name = name;
        }
        ui.separator();
        let entered = file_name_field(ui, &mut self.name);
        file_type_field(ui, &self.types, &mut self.file_type);
        options(ui);
        let can_open = !self.name.trim().is_empty();
        let end = dialog_buttons(ui, "Open", can_open, entered, &mut self.escape)?;
        Some(match end {
            DialogEnd::Accepted => {
                FileChoice::Opened(full_path(&self.browser.folder, self.name.trim()))
            }
            DialogEnd::Cancelled => FileChoice::Cancelled,
        })
    }
}

impl FileChooser {
    /// Example: `FileChooser::new("Open Image", FileTypeList::sketch_images)`.
    pub(super) fn new(title: &'static str, types: fn() -> FileTypeList) -> Self {
        Self {
            title,
            types,
            open: None,
            folder: None,
            size: SIZE,
        }
    }

    /// Offer the file types of another command the next time that the window opens.
    ///
    /// # Example
    /// `chooser.offer(FileTypeList::drawings);`
    pub(super) fn offer(&mut self, types: fn() -> FileTypeList) {
        self.types = types;
    }

    /// Make space for more `rows` of options.
    ///
    /// Example: `FileChooser::new("Resolve Link", FileTypeList::sketch_images).with_rows(3)`.
    pub(super) fn with_rows(mut self, rows: usize) -> Self {
        self.size[1] += rows as f32 * ROW;
        self
    }

    /// Open the window or forget it, as the application wants it.
    fn follow(&mut self, ui: &Ui, is_wanted: bool) {
        if !is_wanted {
            self.open = None;
        } else if self.open.is_none() {
            self.open = Some(OpenChooser::new((self.types)(), self.folder.as_ref()));
            ui.open_popup(self.title);
        }
    }

    /// Draw the window with the `options` of its command below the name of the file.
    ///
    /// # Example
    /// `let choice = chooser.draw(ui, is_wanted, |ui| { ui.check_row("Link", &mut linked); });`
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        is_wanted: bool,
        options: impl FnOnce(&Ui),
    ) -> Option<FileChoice> {
        self.follow(ui, is_wanted);
        center_dialog(ui, self.size);
        let _window = ui.modal_dialog(self.title)?;
        let Some(open) = &mut self.open else {
            ui.close_current_popup();
            return None;
        };
        let choice = open.contents(ui, options)?;
        if matches!(choice, FileChoice::Opened(_)) {
            self.folder = Some(open.browser.folder.clone());
        }
        Some(choice)
    }
}
