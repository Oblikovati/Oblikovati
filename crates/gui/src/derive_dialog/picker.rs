// SPDX-License-Identifier: GPL-2.0-only
//! Component file picker modal launched by the Derive command before opening Derived Part.
use crate::application::document_saving::folder_browser::{
    DialogEnd, FileTypeList, dialog_buttons, full_path,
};
use crate::feature_properties::file_picker::FilePickerCore;
use imgui::Ui;
use std::path::Path;

const PICKER_TITLE: &str = "Select Component";

pub(super) enum PickerOutcome {
    Pending,
    Selected(String),
    Cancelled,
}

pub(super) struct ComponentPicker {
    core: FilePickerCore,
    open: bool,
}

impl Default for ComponentPicker {
    fn default() -> Self {
        Self {
            core: FilePickerCore::new(FileTypeList::opening()),
            open: false,
        }
    }
}

impl ComponentPicker {
    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    pub(super) fn is_opening(&self) -> bool {
        self.core.is_opening(self.open)
    }

    pub(super) fn open_in(&mut self, initial_dir: Option<&Path>) {
        self.core.open_in(initial_dir);
        self.open = true;
    }

    pub(super) fn close(&mut self) {
        self.open = false;
        self.core.opening = false;
        self.core.file_name.clear();
    }

    pub(super) fn draw(&mut self, ui: &Ui) -> PickerOutcome {
        if !self.open {
            return PickerOutcome::Pending;
        }
        let outcome = self.core.draw_modal(
            ui,
            PICKER_TITLE,
            |core, ui, _| {
                let resolved = full_path(&core.browser.folder, &core.file_name);
                ui.close_current_popup();
                Some(PickerOutcome::Selected(resolved))
            },
            |core, ui, submitted, can_open| {
                let end = dialog_buttons(ui, "Open", can_open, submitted, &mut core.escape);
                match end {
                    Some(DialogEnd::Accepted) if can_open => {
                        if core.browser.enter_highlighted_folder() {
                            return PickerOutcome::Pending;
                        }
                        let resolved = core.resolved_path().unwrap_or_default();
                        ui.close_current_popup();
                        PickerOutcome::Selected(resolved)
                    }
                    Some(DialogEnd::Cancelled) => {
                        ui.close_current_popup();
                        PickerOutcome::Cancelled
                    }
                    _ => PickerOutcome::Pending,
                }
            },
        );
        let outcome = outcome.unwrap_or(PickerOutcome::Pending);
        if !matches!(outcome, PickerOutcome::Pending) {
            self.close();
        }
        outcome
    }
}
