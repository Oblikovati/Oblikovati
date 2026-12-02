// SPDX-License-Identifier: GPL-2.0-only
//! Exchange file picker modal launched by the Import command.
use crate::application::document_saving::folder_browser::FileTypeList;
use crate::feature_properties::file_picker::FilePickerCore;
use crate::widget_abi;
use imgui::{Key, Ui};
use std::path::Path;

pub(super) const PICKER_TITLE: &str = "Import File";

pub(super) enum ImportPickerOutcome {
    Pending,
    OpenFile(String),
    OpenOptions(String),
    Cancelled,
}

pub(super) struct ImportPicker {
    core: FilePickerCore,
    open: bool,
    popup_was_open: bool,
}

impl Default for ImportPicker {
    fn default() -> Self {
        Self {
            core: FilePickerCore::new(FileTypeList::importing()),
            open: false,
            popup_was_open: false,
        }
    }
}

impl ImportPicker {
    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    pub(super) fn is_opening(&self) -> bool {
        self.core.is_opening(self.open)
    }

    pub(super) fn open_in(&mut self, initial_dir: Option<&Path>) {
        self.core.open_in(initial_dir);
        self.open = true;
        self.popup_was_open = false;
    }

    pub(super) fn reopen_current(&mut self) {
        self.open = true;
        self.core.opening = true;
        self.popup_was_open = false;
    }

    pub(super) fn close(&mut self) {
        self.open = false;
        self.core.opening = false;
    }

    pub(super) fn draw(&mut self, ui: &Ui) -> ImportPickerOutcome {
        if !self.open {
            return ImportPickerOutcome::Pending;
        }
        let mut popup_was_open = self.popup_was_open;
        let outcome = self.core.draw_modal(
            ui,
            PICKER_TITLE,
            |core, ui, _| {
                let resolved = core.resolved_path()?;
                ui.close_current_popup();
                Some(ImportPickerOutcome::OpenFile(resolved))
            },
            |core, ui, submitted, can_open| {
                let selected = core.resolved_path();
                let can_options = selected.as_deref().is_some_and(is_stl_path);
                ui.dummy([0., 4.]);
                let options_clicked = {
                    let _disabled = (!can_options).then(|| ui.begin_disabled(true));
                    widget_abi::button(ui, "Options", [84., 28.])
                };
                ui.same_line_with_spacing(0., 12.);
                let open_clicked = {
                    let _disabled = (!can_open).then(|| ui.begin_disabled(true));
                    widget_abi::button(ui, "Open", [84., 28.]) || (submitted && can_open)
                };
                ui.same_line_with_spacing(0., 8.);
                let escape_pressed = ui.is_key_pressed_no_repeat(Key::Escape);
                let cancel_clicked = widget_abi::button(ui, "Cancel", [84., 28.])
                    || (escape_pressed && !popup_was_open);
                popup_was_open = widget_abi::any_popup_open(ui);

                if options_clicked && let Some(path) = selected {
                    ui.close_current_popup();
                    ImportPickerOutcome::OpenOptions(path)
                } else if open_clicked && can_open {
                    if core.browser.enter_highlighted_folder() {
                        return ImportPickerOutcome::Pending;
                    }
                    if let Some(path) = selected {
                        ui.close_current_popup();
                        ImportPickerOutcome::OpenFile(path)
                    } else {
                        ImportPickerOutcome::Pending
                    }
                } else if cancel_clicked {
                    ui.close_current_popup();
                    core.file_name.clear();
                    ImportPickerOutcome::Cancelled
                } else {
                    ImportPickerOutcome::Pending
                }
            },
        );
        self.popup_was_open = popup_was_open;
        let outcome = outcome.unwrap_or(ImportPickerOutcome::Pending);
        match &outcome {
            ImportPickerOutcome::OpenOptions(_) => self.open = false,
            ImportPickerOutcome::OpenFile(_) | ImportPickerOutcome::Cancelled => self.close(),
            ImportPickerOutcome::Pending => {}
        }
        outcome
    }
}

pub(super) fn is_stl_path(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("stl"))
}
