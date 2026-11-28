// SPDX-License-Identifier: GPL-2.0-only
//! Transient Save As and punch-eligibility warning modals for Extract iFeature (#3918).
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, FileTypeList, FolderBrowser, center_dialog, dialog_buttons,
    file_name_field, file_type_field, full_path,
};
use crate::application::file_system::{GuiFolders, NativeFolders};
use crate::widget_abi;
use imgui::Ui;
use std::rc::Rc;

pub(super) const SAVE_AS_TITLE: &str = "Save As";
pub(super) const PUNCH_WARNING_TITLE: &str = "Punch Placement Sketch";
const DEFAULT_IFEATURE_FILE: &str = "iFeature1.oif";

/// Outcome of the Extract iFeature Save As modal in a single frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SaveAsOutcome {
    Saved(String),
    Cancelled,
}

/// Transient Save As modal offering reusable-feature (`.oif` / `.ide`) files.
pub(super) struct ExtractSaveAsModal {
    browser: FolderBrowser,
    name: String,
    types: FileTypeList,
    file_type: usize,
    escape: DialogEscape,
    open_requested: bool,
    pub(super) active: bool,
}

impl Default for ExtractSaveAsModal {
    fn default() -> Self {
        let folders: Rc<dyn GuiFolders> = Rc::new(NativeFolders);
        let mut browser = FolderBrowser::new(folders);
        browser.folders_select_first = true;
        Self {
            browser,
            name: DEFAULT_IFEATURE_FILE.to_owned(),
            types: FileTypeList::ifeatures(),
            file_type: 0,
            escape: DialogEscape::default(),
            open_requested: false,
            active: false,
        }
    }
}

impl ExtractSaveAsModal {
    pub(super) fn request(&mut self) {
        self.browser.reset();
        self.name = DEFAULT_IFEATURE_FILE.to_owned();
        self.file_type = 0;
        self.open_requested = true;
        self.active = true;
    }

    pub(super) fn is_opening(&self) -> bool {
        self.open_requested || self.browser.selection_redraw
    }

    pub(super) fn close(&mut self) {
        self.open_requested = false;
        self.active = false;
    }

    pub(super) fn draw(&mut self, ui: &Ui) -> Option<SaveAsOutcome> {
        if !self.active {
            return None;
        }
        if std::mem::take(&mut self.open_requested) {
            ui.open_popup(SAVE_AS_TITLE);
        }
        center_dialog(ui, [780., 440.]);
        let Some(_modal) = ui.begin_modal_popup(SAVE_AS_TITLE) else {
            return None;
        };
        let filter = self.types.filter(self.file_type);
        if let Some(chosen) = self.browser.controls(ui, "Save in", filter) {
            self.name = chosen;
        }
        ui.separator();
        let entered = file_name_field(ui, &mut self.name);
        file_type_field(ui, &self.types, &mut self.file_type);
        let can_save = !self.name.trim().is_empty();
        let end = dialog_buttons(ui, "Save", can_save, entered, &mut self.escape);
        let outcome = match end {
            Some(DialogEnd::Accepted) => {
                let path = full_path(&self.browser.folder, self.name.trim());
                Some(SaveAsOutcome::Saved(path))
            }
            Some(DialogEnd::Cancelled) => Some(SaveAsOutcome::Cancelled),
            None => None,
        };
        if outcome.is_some() {
            self.active = false;
            ui.close_current_popup();
        }
        outcome
    }
}

/// Transient modal reporting that a feature's sketch does not qualify as a punch placement sketch.
#[derive(Default)]
pub(super) struct PunchWarningModal {
    open_requested: bool,
    pub(super) active: bool,
    message: String,
}

impl PunchWarningModal {
    pub(super) fn request(&mut self, message: String) {
        self.message = message;
        self.open_requested = true;
        self.active = true;
    }

    pub(super) fn is_opening(&self) -> bool {
        self.open_requested
    }

    pub(super) fn close(&mut self) {
        self.open_requested = false;
        self.active = false;
        self.message.clear();
    }

    pub(super) fn draw(&mut self, ui: &Ui) {
        if !self.active {
            return;
        }
        if std::mem::take(&mut self.open_requested) {
            ui.open_popup(PUNCH_WARNING_TITLE);
        }
        center_dialog(ui, [440., 170.]);
        let Some(_modal) = ui.begin_modal_popup(PUNCH_WARNING_TITLE) else {
            return;
        };
        ui.text_wrapped(&self.message);
        ui.dummy([0., 10.]);
        ui.separator();
        ui.dummy([0., 4.]);
        if widget_abi::button(ui, "OK", [80., 28.]) {
            self.active = false;
            ui.close_current_popup();
        }
    }
}
