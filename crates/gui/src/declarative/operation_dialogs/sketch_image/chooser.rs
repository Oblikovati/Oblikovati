// SPDX-License-Identifier: GPL-2.0-only
//! The window that selects the file of a new sketch image.

use super::GuiSketchImageAction as Ask;
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, FileTypeList, FolderBrowser, center_dialog, dialog_buttons,
    file_name_field, file_type_field, full_path,
};
use crate::application::file_system::NativeFolders;
use imgui::Ui;
use std::rc::Rc;

pub(super) const WINDOW: &str = "Open Image";
const SIZE: [f32; 2] = [760., 500.];

/// The window starts again each time, thus Link is off and the name is empty.
#[derive(Default)]
pub(super) struct ImageChooser {
    open: Option<OpenChooser>,
    /// The folder of the last accepted file.
    folder: Option<String>,
}

struct OpenChooser {
    browser: FolderBrowser,
    name: String,
    types: FileTypeList,
    file_type: usize,
    linked: bool,
    escape: DialogEscape,
}

impl OpenChooser {
    fn new(folder: Option<&String>) -> Self {
        let mut browser = FolderBrowser::new(Rc::new(NativeFolders));
        if let Some(folder) = folder {
            browser.folder.clone_from(folder);
        }
        browser.refresh();
        Self {
            browser,
            name: String::new(),
            types: FileTypeList::sketch_images(),
            file_type: 0,
            linked: false,
            escape: DialogEscape::default(),
        }
    }

    fn contents(&mut self, ui: &Ui) -> Option<Ask> {
        let filter = self.types.filter(self.file_type);
        if let Some(name) = self.browser.controls(ui, "Look in", filter) {
            self.name = name;
        }
        ui.separator();
        let entered = file_name_field(ui, &mut self.name);
        file_type_field(ui, &self.types, &mut self.file_type);
        ui.check_row("Link", &mut self.linked);
        let can_open = !self.name.trim().is_empty();
        match dialog_buttons(ui, "Open", can_open, entered, &mut self.escape)? {
            DialogEnd::Accepted => Some(Ask::PickFile {
                path: full_path(&self.browser.folder, self.name.trim()),
                linked: self.linked,
            }),
            DialogEnd::Cancelled => Some(Ask::CancelFile),
        }
    }
}

impl ImageChooser {
    /// Open the window or forget it, as the application wants it.
    fn follow(&mut self, ui: &Ui, is_wanted: bool) {
        if !is_wanted {
            self.open = None;
        } else if self.open.is_none() {
            self.open = Some(OpenChooser::new(self.folder.as_ref()));
            ui.open_popup(WINDOW);
        }
    }

    pub(super) fn draw(&mut self, ui: &Ui, is_wanted: bool, asked: &mut Vec<Ask>) {
        self.follow(ui, is_wanted);
        center_dialog(ui, SIZE);
        let Some(_window) = ui.modal_dialog(WINDOW) else {
            return;
        };
        let Some(open) = &mut self.open else {
            return ui.close_current_popup();
        };
        let Some(answer) = open.contents(ui) else {
            return;
        };
        if matches!(answer, Ask::PickFile { .. }) {
            self.folder = Some(open.browser.folder.clone());
        }
        asked.push(answer);
        ui.close_current_popup();
    }
}
