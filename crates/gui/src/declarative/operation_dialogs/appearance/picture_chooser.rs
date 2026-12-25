// SPDX-License-Identifier: GPL-2.0-only
//! The window that chooses a picture file for an image slot.

use super::types::GuiAppearanceAction as Ask;
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, FileTypeList, FolderBrowser, center_dialog, dialog_buttons,
    file_name_field, file_type_field, full_path,
};
use crate::application::file_system::NativeFolders;
use imgui::Ui;
use oblikovati_command_core::SurfacePicture;
use std::{path::Path, rc::Rc};

const WINDOW: &str = "Select Image File";
const SIZE: [f32; 2] = [760., 480.];

#[derive(Default)]
pub(super) struct PictureChooser {
    chooser: Option<Chooser>,
}

struct Chooser {
    browser: FolderBrowser,
    name: String,
    types: FileTypeList,
    file_type: usize,
    escape: DialogEscape,
    refusal: String,
}

impl Chooser {
    fn new() -> Self {
        let mut browser = FolderBrowser::new(Rc::new(NativeFolders));
        browser.refresh();
        Self {
            browser,
            name: String::new(),
            types: FileTypeList::pictures(),
            file_type: 0,
            escape: DialogEscape::default(),
            refusal: String::new(),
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
        if !self.refusal.is_empty() {
            ui.plain_text_wrapped(&self.refusal);
        }
        let can_open = !self.name.trim().is_empty();
        match dialog_buttons(ui, "Open", can_open, entered, &mut self.escape)? {
            DialogEnd::Accepted => self.picked(),
            DialogEnd::Cancelled => Some(Ask::CancelPicture),
        }
    }

    /// A file that is not a picture keeps the window open and tells the cause.
    fn picked(&mut self) -> Option<Ask> {
        let path = full_path(&self.browser.folder, self.name.trim());
        match read_picture(Path::new(&path)) {
            Ok((name, picture)) => Some(Ask::PickPicture(name, picture)),
            Err(cause) => {
                self.refusal = cause;
                None
            }
        }
    }
}

impl PictureChooser {
    pub(super) fn draw(&mut self, ui: &Ui, is_wanted: bool, asked: &mut Vec<Ask>) {
        if !is_wanted {
            self.chooser = None;
        } else if self.chooser.is_none() {
            self.chooser = Some(Chooser::new());
            ui.open_popup(WINDOW);
        }
        center_dialog(ui, SIZE);
        let Some(_window) = ui.modal_dialog(WINDOW) else {
            return;
        };
        let Some(chooser) = &mut self.chooser else {
            return ui.close_current_popup();
        };
        if let Some(answer) = chooser.contents(ui) {
            asked.push(answer);
            ui.close_current_popup();
        }
    }
}

/// The plain name and the pixels of a picture file.
pub(super) fn read_picture(path: &Path) -> Result<(String, SurfacePicture), String> {
    let shown = path.display();
    let expected = "expected a PNG, JPEG or BMP picture";
    let picture = image::open(path).map_err(|cause| format!("{shown}: {expected}: {cause}"))?;
    let picture = picture.to_rgb8();
    let extent = [picture.width(), picture.height()];
    let rgb = picture.pixels().map(|pixel| pixel.0).collect();
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let rgb = std::sync::Arc::new(rgb);
    Ok((name.into_owned(), SurfacePicture { extent, rgb }))
}
