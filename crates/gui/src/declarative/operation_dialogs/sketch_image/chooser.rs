// SPDX-License-Identifier: GPL-2.0-only
//! The window that selects the file of a new sketch image.

use super::GuiSketchImageAction as Ask;
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::FileTypeList;
use crate::declarative::operation_dialogs::file_chooser::{FileChoice, FileChooser};
use imgui::Ui;

const WINDOW: &str = "Open Image";

pub(super) struct ImageChooser {
    files: FileChooser,
    linked: bool,
}

impl Default for ImageChooser {
    fn default() -> Self {
        Self {
            files: FileChooser::new(WINDOW, FileTypeList::sketch_images),
            linked: false,
        }
    }
}

impl ImageChooser {
    pub(super) fn draw(&mut self, ui: &Ui, is_wanted: bool, asked: &mut Vec<Ask>) {
        // Link is off each time the window opens.
        self.linked &= is_wanted;
        let linked = &mut self.linked;
        let choice = self.files.draw(ui, is_wanted, |ui| {
            ui.check_row("Link", linked);
        });
        asked.extend(choice.map(|choice| match choice {
            FileChoice::Opened(path) => Ask::PickFile {
                path,
                linked: self.linked,
            },
            FileChoice::Cancelled => Ask::CancelFile,
        }));
    }
}
