// SPDX-License-Identifier: GPL-2.0-only
//! The window that asks for the file of a linked image when it is not at its place.

use super::{GuiMissingImage, GuiSketchImageAction as Ask};
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::FileTypeList;
use crate::declarative::operation_dialogs::file_chooser::{FileChoice, FileChooser};
use imgui::Ui;

pub(super) const WINDOW: &str = "Resolve Link";

pub(super) struct MissingImageUi {
    files: FileChooser,
    /// The file that the open window asks for.
    asked: Option<GuiMissingImage>,
}

impl Default for MissingImageUi {
    fn default() -> Self {
        Self {
            files: FileChooser::new(WINDOW, FileTypeList::sketch_images).with_rows(3),
            asked: None,
        }
    }
}

impl MissingImageUi {
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        missing: Option<&GuiMissingImage>,
        asked: &mut Vec<Ask>,
    ) {
        // The window starts again for each file, thus it does not keep the name of the last one.
        let is_same = self.asked.as_ref() == missing;
        self.asked = missing.cloned();
        let mut skips = false;
        let choice = self.files.draw(ui, is_same && missing.is_some(), |ui| {
            skips = missing.is_some_and(|missing| describe(ui, missing));
        });
        asked.extend(match choice {
            Some(FileChoice::Opened(path)) => Some(Ask::ResolveLink(path)),
            Some(FileChoice::Cancelled) => Some(Ask::SkipAllLinks),
            None => skips.then_some(Ask::SkipLink),
        });
    }
}

/// Tell the missing file and its document. True when the user presses Skip.
fn describe(ui: &Ui, missing: &GuiMissingImage) -> bool {
    ui.separator();
    ui.plain_text_wrapped(format!("Missing file: {}", missing.file));
    ui.plain_text_wrapped(format!("Referenced by: {}", missing.document));
    ui.push_button("Skip")
}
