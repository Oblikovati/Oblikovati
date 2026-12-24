// SPDX-License-Identifier: GPL-2.0-only
//! The Save As window that chooses the folder and the name of the new component. It writes no file.

use super::draft::ComponentDraft;
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, FileTypeList, FolderBrowser, center_dialog, dialog_buttons,
    file_name_field, file_type_field, native_file_type, proposed_file_name,
};
use crate::application::file_system::NativeFolders;
use imgui::Ui;
use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART};
use std::{path::Path, rc::Rc};

const WINDOW: &str = "Save As##component-file";
const SIZE: [f32; 2] = [760., 480.];

#[derive(Default)]
pub(super) struct LocationChooser {
    chooser: Option<Chooser>,
}

struct Chooser {
    browser: FolderBrowser,
    name: String,
    types: FileTypeList,
    file_type: usize,
    escape: DialogEscape,
    opening: bool,
}

impl LocationChooser {
    /// Start in the folder of the window, when that folder exists.
    pub(super) fn open(&mut self, draft: &ComponentDraft) {
        let is_assembly = draft.template().is_some_and(|it| it.is_assembly());
        let kind = if is_assembly {
            DOCUMENT_ASSEMBLY
        } else {
            DOCUMENT_PART
        };
        let native = native_file_type(Some(kind));
        let mut browser = FolderBrowser::new(Rc::new(NativeFolders));
        browser.folders_select_first = true;
        if Path::new(draft.location.trim()).is_dir() {
            browser.folder = draft.location.trim().to_owned();
        }
        browser.refresh();
        self.chooser = Some(Chooser {
            browser,
            name: proposed_file_name(draft.name.trim(), native.extension),
            types: FileTypeList::saving(native),
            file_type: 0,
            escape: DialogEscape::default(),
            opening: true,
        });
    }

    pub(super) fn draw(&mut self, ui: &Ui, draft: &mut ComponentDraft) {
        let Some(chooser) = &mut self.chooser else {
            return;
        };
        if std::mem::take(&mut chooser.opening) {
            ui.open_popup(WINDOW);
        }
        center_dialog(ui, SIZE);
        let Some(_window) = ui.begin_modal_popup(WINDOW) else {
            return;
        };
        crate::accessibility::record_dialog(ui, "Save As");
        let Some(end) = chooser.contents(ui) else {
            return;
        };
        if end == DialogEnd::Accepted {
            draft.location.clone_from(&chooser.browser.folder);
            draft.name = file_stem(&chooser.name);
        }
        self.chooser = None;
        ui.close_current_popup();
    }
}

impl Chooser {
    fn contents(&mut self, ui: &Ui) -> Option<DialogEnd> {
        let filter = self.types.filter(self.file_type);
        if let Some(name) = self.browser.controls(ui, "Save in", filter) {
            self.name = name;
        }
        ui.separator();
        let entered = file_name_field(ui, &mut self.name);
        let shown = format!("File name: {}", self.name);
        crate::accessibility::record_input(ui, &shown, true);
        file_type_field(ui, &self.types, &mut self.file_type);
        let can_save = !file_stem(&self.name).is_empty();
        dialog_buttons(ui, "Save", can_save, entered, &mut self.escape)
    }
}

/// The component has the name of its file without the extension.
fn file_stem(name: &str) -> String {
    let stem = Path::new(name.trim()).file_stem();
    stem.unwrap_or_default().to_string_lossy().into_owned()
}
