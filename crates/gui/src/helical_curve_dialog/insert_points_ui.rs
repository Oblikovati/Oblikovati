// SPDX-License-Identifier: GPL-2.0-only
//! Excel point-data file picker (`Open`) and nested `File Open Options` modal for 3D Sketch Insert -> Points.
use crate::application::document_saving::file_list::FileRequest;
use crate::application::document_saving::folder_browser::{
    FileTypeList, FolderBrowser, center_dialog, file_name_field_focused, file_type_field, full_path,
};
use crate::application::file_system::NativeFolders;
use crate::{GuiCommandState, GuiShellAction, GuiSpatialSketchAction, widget_abi};
use imgui::{Key, StyleColor, Ui};
use oblikovati_model::spatial_sketch::SpatialPointImportMode;
use std::{path::Path, rc::Rc};

const PICKER_TITLE: &str = "Open";
const OPTIONS_TITLE: &str = "File Open Options";
const PICKER_SIZE: [f32; 2] = [860., 480.];
const RADIO_BLUE: [f32; 4] = [0.06, 0.45, 0.85, 1.0];

pub(crate) struct SpatialInsertPointsDialog {
    browser: FolderBrowser,
    document: Option<u64>,
    open: bool,
    opening: bool,
    focus_file_name: bool,
    file_name: String,
    types: FileTypeList,
    file_type: usize,
    mode: SpatialPointImportMode,
    options_open: bool,
    options_opening: bool,
    options_draft: SpatialPointImportMode,
    popup_was_open: bool,
}

impl Default for SpatialInsertPointsDialog {
    fn default() -> Self {
        let mut browser = FolderBrowser::new(Rc::new(NativeFolders));
        browser.folders_select_first = true;
        Self {
            browser,
            document: None,
            open: false,
            opening: false,
            focus_file_name: false,
            file_name: String::new(),
            types: FileTypeList::excel_points(),
            file_type: 0,
            mode: SpatialPointImportMode::CreatePoints,
            options_open: false,
            options_opening: false,
            options_draft: SpatialPointImportMode::CreatePoints,
            popup_was_open: false,
        }
    }
}

impl SpatialInsertPointsDialog {
    pub(crate) fn is_opening(&self) -> bool {
        self.open
            && (self.opening
                || self.focus_file_name
                || self.options_opening
                || self.browser.selection_redraw)
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState) {
        let Some(document) = state.document else {
            return;
        };
        if state.active_spatial_sketch.is_none() {
            return;
        }
        let initial_dir = state
            .browser
            .as_ref()
            .and_then(|b| b.path.as_deref())
            .and_then(|p| Path::new(p).parent());
        if let Some(dir) = initial_dir.filter(|path| path.is_dir()) {
            self.browser.folder = dir.display().to_string();
        }
        self.document = Some(document);
        self.file_name.clear();
        self.file_type = 0;
        self.mode = SpatialPointImportMode::CreatePoints;
        self.options_open = false;
        self.options_opening = false;
        self.options_draft = SpatialPointImportMode::CreatePoints;
        self.browser.begin_showing();
        self.browser.refresh();
        self.open = true;
        self.opening = true;
        self.focus_file_name = true;
        self.popup_was_open = false;
    }

    pub(crate) fn close(&mut self) {
        self.document = None;
        self.open = false;
        self.opening = false;
        self.focus_file_name = false;
        self.options_open = false;
        self.options_opening = false;
        self.file_name.clear();
    }

    fn resolved_selected(&self) -> Option<String> {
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

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.open {
            return;
        }
        if self.document != state.document || state.active_spatial_sketch.is_none() {
            self.close();
            return;
        }
        if std::mem::take(&mut self.opening) {
            ui.open_popup(PICKER_TITLE);
        }
        center_dialog(ui, PICKER_SIZE);
        let Some(_modal) = ui.begin_modal_popup(PICKER_TITLE) else {
            return;
        };

        let filter = self.types.filter(self.file_type);
        if let Some(picked) = self.browser.controls(ui, "Look in", filter) {
            self.file_name = picked;
        }
        if let FileRequest::Open(file) = self.browser.take_request() {
            self.file_name = file;
            if let Some(resolved) = self.resolved_selected() {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ImportPoints {
                        path: resolved,
                        mode: self.mode,
                    },
                ));
                ui.close_current_popup();
                self.close();
                return;
            }
        }
        ui.separator();
        ui.dummy([0., 4.]);
        let request_focus = std::mem::take(&mut self.focus_file_name);
        let submitted = file_name_field_focused(ui, &mut self.file_name, request_focus);
        file_type_field(ui, &self.types, &mut self.file_type);

        let selected = self.resolved_selected();
        let can_open = self.browser.highlighted_folder().is_some() || selected.is_some();

        ui.dummy([0., 4.]);
        let _help = widget_abi::button(ui, "?", [28., 28.]);
        if ui.is_item_hovered() {
            ui.tooltip_text("Help");
        }
        let buttons_width = 96. + 8. + 84. + 8. + 84.;
        let avail = ui.content_region_avail()[0];
        let right_x = (ui.cursor_pos()[0] + avail - buttons_width).max(ui.cursor_pos()[0] + 40.);
        ui.same_line_with_pos(right_x);
        let options_clicked = widget_abi::button(ui, "Options...", [96., 28.]);
        ui.same_line_with_spacing(0., 8.);
        let open_clicked = {
            let _disabled = (!can_open).then(|| ui.begin_disabled(true));
            widget_abi::button(ui, "Open", [84., 28.]) || (submitted && can_open)
        };
        ui.same_line_with_spacing(0., 8.);
        let escape_pressed =
            !self.options_open && !self.popup_was_open && ui.is_key_pressed_no_repeat(Key::Escape);
        let cancel_clicked = widget_abi::button(ui, "Cancel", [84., 28.]) || escape_pressed;

        if options_clicked {
            self.options_draft = self.mode;
            self.options_open = true;
            self.options_opening = true;
        }

        // Draw nested File Open Options modal inside Open so the file picker stays visible behind it.
        self.draw_options_modal(ui);
        self.popup_was_open = self.options_open || widget_abi::nested_popup_open(ui);

        if open_clicked && can_open {
            if self.browser.enter_highlighted_folder() {
                return;
            }
            if let Some(path) = selected {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ImportPoints {
                        path,
                        mode: self.mode,
                    },
                ));
                ui.close_current_popup();
                self.close();
            }
        } else if cancel_clicked {
            ui.close_current_popup();
            self.close();
        }
    }

    fn draw_options_modal(&mut self, ui: &Ui) {
        if !self.options_open {
            return;
        }
        if std::mem::take(&mut self.options_opening) {
            ui.open_popup(OPTIONS_TITLE);
        }
        let Some(_popup) = ui
            .modal_popup_config(OPTIONS_TITLE)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return;
        };

        ui.text("Import Options");
        ui.child_window("##point-import-options-group")
            .size([240., 96.])
            .border(true)
            .build(|| {
                let _blue = ui.push_style_color(StyleColor::CheckMark, RADIO_BLUE);
                for choice in SpatialPointImportMode::ALL {
                    let _ = ui.radio_button(choice.label(), &mut self.options_draft, choice);
                }
            });

        ui.dummy([0., 4.]);
        ui.separator();
        ui.dummy([0., 4.]);

        let _help = widget_abi::button(ui, "?", [28., 28.]);
        if ui.is_item_hovered() {
            ui.tooltip_text("Help");
        }
        ui.same_line_with_spacing(0., 60.);
        let ok = widget_abi::button(ui, "OK", [72., 28.]);
        ui.same_line_with_spacing(0., 8.);
        let cancel = widget_abi::button(ui, "Cancel", [72., 28.])
            || ui.is_key_pressed_no_repeat(Key::Escape);
        if ok {
            self.mode = self.options_draft;
            ui.close_current_popup();
            self.options_open = false;
        } else if cancel {
            ui.close_current_popup();
            self.options_open = false;
        }
    }
}
