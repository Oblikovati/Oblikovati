// SPDX-License-Identifier: GPL-2.0-only
//! Transient modal dialogs owned by the dockable Drawing View form.
use crate::application::document_saving::folder_browser::{
    BROWSER_COLUMN_WIDTH, DialogEnd, DialogEscape, FileTypeList, FolderBrowser, center_dialog,
    dialog_buttons, file_name_field, file_type_field, full_path,
};
use crate::application::file_system::NativeFolders;
use imgui::Ui;
use std::rc::Rc;

pub(super) const UNSAVED_WARNING_TITLE: &str = "Save Source Document";
pub(super) const FILE_CHOOSER_TITLE: &str = "Open Model";
pub(super) const DEPENDENT_WARNING_TITLE: &str = "Dependent Views";
pub(super) const FORMAT_TEXT_TITLE: &str = "Format Text";

const FONTS: [&str; 3] = ["ISOPEUR", "Arial", "Tahoma"];
const SIZES: [&str; 4] = ["2.5 mm", "3.5 mm", "5.0 mm", "7.0 mm"];
const JUSTIFICATIONS: [&str; 3] = ["Left", "Center", "Right"];
const PROPERTY_TYPES: [&str; 2] = ["View Properties", "Sheet Properties"];
const PROPERTY_SOURCES: [&str; 2] = ["Active View", "Parent Sheet"];
const VIEW_PROPERTIES: [&str; 4] = ["VIEW", "SCALE", "PARENT SHEET", "MODEL STATE"];
const PRECISIONS: [&str; 3] = ["0", "0.1", "0.12"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum UnsavedWarningDecision {
    Save,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DependentWarningDecision {
    Confirm,
    Cancel,
}

pub(super) struct BaseViewModals {
    browser: FolderBrowser,
    file_name: String,
    file_type: usize,
    file_escape: DialogEscape,
    open_file_chooser: bool,
    unsaved_source_name: Option<String>,
    open_unsaved_warning: bool,
    dependent_views: Vec<String>,
    open_dependent_warning: bool,
    open_format_text: bool,
    format_font: usize,
    format_size: usize,
    format_justification: usize,
    format_bold: bool,
    format_italic: bool,
    format_underline: bool,
    format_prop_type: usize,
    format_prop_source: usize,
    format_prop_name: usize,
    format_precision: usize,
    format_draft: String,
}

impl Default for BaseViewModals {
    fn default() -> Self {
        Self {
            browser: FolderBrowser::new(Rc::new(NativeFolders)),
            file_name: String::new(),
            file_type: 0,
            file_escape: DialogEscape::default(),
            open_file_chooser: false,
            unsaved_source_name: None,
            open_unsaved_warning: false,
            dependent_views: Vec::new(),
            open_dependent_warning: false,
            open_format_text: false,
            format_font: 0,
            format_size: 1,
            format_justification: 1,
            format_bold: false,
            format_italic: false,
            format_underline: false,
            format_prop_type: 0,
            format_prop_source: 0,
            format_prop_name: 0,
            format_precision: 0,
            format_draft: "<VIEW>\nSCALE <SCALE>".into(),
        }
    }
}

impl BaseViewModals {
    pub(super) fn needs_frame(&self) -> bool {
        self.open_file_chooser
            || self.open_unsaved_warning
            || self.open_dependent_warning
            || self.open_format_text
    }

    pub(super) fn request_file_chooser(&mut self) {
        self.browser.refresh();
        self.file_name.clear();
        self.open_file_chooser = true;
    }

    pub(super) fn request_unsaved_warning(&mut self, source_name: String) {
        self.unsaved_source_name = Some(source_name);
        self.open_unsaved_warning = true;
    }

    pub(super) fn request_dependent_warning(&mut self, dependents: Vec<String>) {
        self.dependent_views = dependents;
        self.open_dependent_warning = true;
    }

    pub(super) fn request_format_text(&mut self, existing: Option<&str>, is_detail: bool) {
        let default_template = if is_detail {
            "DETAIL <VIEW> (<PARENT SHEET>)\nSCALE <SCALE>"
        } else {
            "<VIEW>\nSCALE <SCALE>"
        };
        self.format_draft = existing
            .filter(|text| !text.is_empty())
            .unwrap_or(default_template)
            .to_owned();
        self.open_format_text = true;
    }

    pub(super) fn request_format_text_template(&mut self, template: &str) {
        self.format_draft = template.to_owned();
        self.format_prop_name = VIEW_PROPERTIES.len() - 1;
        self.open_format_text = true;
    }

    pub(super) fn draw_file_chooser(&mut self, ui: &Ui) -> Option<String> {
        if std::mem::take(&mut self.open_file_chooser) {
            ui.open_popup(FILE_CHOOSER_TITLE);
        }
        center_dialog(ui, [820., 460.]);
        let _chooser = ui.begin_modal_popup(FILE_CHOOSER_TITLE)?;
        crate::accessibility::record_dialog(ui, FILE_CHOOSER_TITLE);
        let types = FileTypeList::any();
        ui.columns(2, "base-view-file-chooser", true);
        ui.set_column_width(0, BROWSER_COLUMN_WIDTH);
        if let Some(name) = self.browser.controls(ui, "Look in", types.filter(0)) {
            self.file_name = name;
        }
        ui.next_column();
        ui.child_window("##base-view-file-preview")
            .size([0., 110.])
            .border(true)
            .build(|| ui.text_disabled("Model Preview"));
        ui.columns(1, "base-view-file-chooser-end", false);
        let entered = file_name_field(ui, &mut self.file_name);
        file_type_field(ui, &types, &mut self.file_type);
        let can_open = !self.file_name.trim().is_empty();
        let end = dialog_buttons(ui, "Open", can_open, entered, &mut self.file_escape);
        let chosen = if end == Some(DialogEnd::Accepted) {
            let trimmed = self.file_name.trim();
            if std::path::Path::new(trimmed).is_absolute() {
                Some(trimmed.to_owned())
            } else {
                Some(full_path(&self.browser.folder, trimmed))
            }
        } else {
            None
        };
        if end.is_some() {
            ui.close_current_popup();
        }
        chosen
    }

    pub(super) fn draw_unsaved_warning(&mut self, ui: &Ui) -> Option<UnsavedWarningDecision> {
        if std::mem::take(&mut self.open_unsaved_warning) {
            ui.open_popup(UNSAVED_WARNING_TITLE);
        }
        center_dialog(ui, [480., 170.]);
        let _popup = ui.begin_modal_popup(UNSAVED_WARNING_TITLE)?;
        crate::accessibility::record_dialog(ui, UNSAVED_WARNING_TITLE);
        let name = self.unsaved_source_name.as_deref().unwrap_or("Part");
        ui.text_wrapped(format!(
            "The source document \"{name}\" has not been saved and must be saved before placing a drawing view."
        ));
        ui.spacing();
        ui.separator();
        ui.spacing();
        if crate::accessibility::button(ui, "Save", [90., 0.], true) {
            ui.close_current_popup();
            return Some(UnsavedWarningDecision::Save);
        }
        ui.same_line();
        if crate::accessibility::button(ui, "Cancel", [90., 0.], true)
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
        {
            ui.close_current_popup();
            return Some(UnsavedWarningDecision::Cancel);
        }
        None
    }

    pub(super) fn draw_dependent_warning(&mut self, ui: &Ui) -> Option<DependentWarningDecision> {
        if std::mem::take(&mut self.open_dependent_warning) {
            ui.open_popup(DEPENDENT_WARNING_TITLE);
        }
        center_dialog(ui, [480., 190.]);
        let _popup = ui.begin_modal_popup(DEPENDENT_WARNING_TITLE)?;
        crate::accessibility::record_dialog(ui, DEPENDENT_WARNING_TITLE);
        let list = self.dependent_views.join(", ");
        ui.text_wrapped(format!(
            "Reorienting this base view will update dependent projected view(s): {list}."
        ));
        ui.spacing();
        ui.separator();
        ui.spacing();
        if crate::accessibility::button(ui, "OK", [90., 0.], true) {
            ui.close_current_popup();
            return Some(DependentWarningDecision::Confirm);
        }
        ui.same_line();
        if crate::accessibility::button(ui, "Cancel", [90., 0.], true)
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
        {
            ui.close_current_popup();
            return Some(DependentWarningDecision::Cancel);
        }
        None
    }

    pub(super) fn draw_format_text(&mut self, ui: &Ui) -> Option<Option<String>> {
        if std::mem::take(&mut self.open_format_text) {
            ui.open_popup(FORMAT_TEXT_TITLE);
        }
        center_dialog(ui, [520., 340.]);
        let _popup = ui.begin_modal_popup(FORMAT_TEXT_TITLE)?;
        crate::accessibility::record_dialog(ui, FORMAT_TEXT_TITLE);
        ui.text("Text Formatting");
        ui.set_next_item_width(130.);
        crate::accessibility::combo_simple_string(ui, "Font", &mut self.format_font, &FONTS, true);
        ui.same_line();
        ui.set_next_item_width(90.);
        crate::accessibility::combo_simple_string(ui, "Size", &mut self.format_size, &SIZES, true);
        crate::accessibility::checkbox(ui, "Bold", &mut self.format_bold, true);
        ui.same_line();
        crate::accessibility::checkbox(ui, "Italic", &mut self.format_italic, true);
        ui.same_line();
        crate::accessibility::checkbox(ui, "Underline", &mut self.format_underline, true);
        ui.same_line();
        ui.set_next_item_width(90.);
        crate::accessibility::combo_simple_string(
            ui,
            "Justification",
            &mut self.format_justification,
            &JUSTIFICATIONS,
            true,
        );
        ui.separator();
        ui.text("Properties");
        ui.set_next_item_width(140.);
        crate::accessibility::combo_simple_string(
            ui,
            "Type",
            &mut self.format_prop_type,
            &PROPERTY_TYPES,
            true,
        );
        ui.same_line();
        ui.set_next_item_width(130.);
        crate::accessibility::combo_simple_string(
            ui,
            "Source",
            &mut self.format_prop_source,
            &PROPERTY_SOURCES,
            true,
        );
        ui.set_next_item_width(140.);
        crate::accessibility::combo_simple_string(
            ui,
            "Property",
            &mut self.format_prop_name,
            &VIEW_PROPERTIES,
            true,
        );
        ui.same_line();
        ui.set_next_item_width(80.);
        crate::accessibility::combo_simple_string(
            ui,
            "Precision",
            &mut self.format_precision,
            &PRECISIONS,
            true,
        );
        ui.same_line();
        if crate::accessibility::button(ui, "Add Parameter", [0., 0.], true) {
            let token = VIEW_PROPERTIES[self.format_prop_name];
            self.format_draft.push_str(&format!("<{token}>"));
        }
        ui.separator();
        ui.input_text_multiline("##format-text-body", &mut self.format_draft, [-1., 100.])
            .build();
        crate::accessibility::record_input(ui, "Format Text Body", true);
        ui.spacing();
        if crate::accessibility::button(ui, "OK", [90., 0.], true) {
            ui.close_current_popup();
            return Some(Some(self.format_draft.clone()));
        }
        ui.same_line();
        if crate::accessibility::button(ui, "Cancel", [90., 0.], true)
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
        {
            ui.close_current_popup();
            return Some(None);
        }
        None
    }
}
