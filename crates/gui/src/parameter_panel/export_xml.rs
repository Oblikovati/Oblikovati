// SPDX-License-Identifier: GPL-2.0-only
//! Parameters Export to XML and Options modals.
use crate::accessible_controls::AccessibleControls;
use crate::{GuiAccessibleRole, accessibility::record_last_item};
use crate::{GuiParameterAction, GuiParameterDrafts, GuiParameterRow, GuiParameterSnapshot};
use imgui::{Key, TableColumnFlags, TableColumnSetup, TableFlags, TableRowFlags, Ui};

const EXPORT_TITLE: &str = "Export Parameters to XML";
const OPTIONS_TITLE: &str = "Export XML Options";
const COLUMNS: [&str; 10] = [
    "Name",
    "Consumed By",
    "Unit",
    "Equation",
    "Nominal Value",
    "Model Value",
    "Tolerance",
    "Key",
    "Export",
    "Comment",
];

/// Modal state for exporting document parameters to XML.
#[derive(Default)]
pub(super) struct ParameterExportXml {
    open_requested: bool,
    options_requested: bool,
    key_only: bool,
    draft_key_only: bool,
    filename: String,
    document: u64,
}

impl ParameterExportXml {
    pub(super) fn request(&mut self, document: u64, default_filename: String) {
        self.document = document;
        self.filename = default_filename;
        self.open_requested = true;
    }

    pub(super) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiParameterAction>) {
        if std::mem::take(&mut self.open_requested) {
            ui.open_popup(EXPORT_TITLE);
        }
        let Some(_popup) = ui.modal_dialog(EXPORT_TITLE) else {
            return;
        };
        self.draw_export_fields(ui);
        self.draw_export_buttons(ui, actions);
        self.draw_options_modal(ui);
    }

    fn draw_export_fields(&mut self, ui: &Ui) {
        ui.plain_text("File name:");
        ui.set_next_item_width(280.);
        ui.input_text("##export-xml-file", &mut self.filename)
            .build();
        ui.tell_field("File name", &self.filename);
        let scope = if self.key_only {
            "Key Parameters Only"
        } else {
            "All Parameters"
        };
        ui.plain_text(format!("Scope: {scope}"));
    }

    fn draw_export_buttons(&mut self, ui: &Ui, actions: &mut Vec<GuiParameterAction>) {
        if crate::widget_abi::button(ui, "Options...", [0., 0.]) {
            (self.draft_key_only, self.options_requested) = (self.key_only, true);
        }
        ui.same_line();
        if crate::widget_abi::button(ui, "Save", [0., 0.]) && !self.filename.trim().is_empty() {
            self.submit_export_xml(ui, actions);
        }
        ui.same_line();
        if crate::widget_abi::button(ui, "Cancel", [0., 0.])
            || ui.is_key_pressed_no_repeat(Key::Escape)
        {
            ui.close_current_popup();
        }
    }

    fn submit_export_xml(&self, ui: &Ui, actions: &mut Vec<GuiParameterAction>) {
        actions.push(GuiParameterAction::ExportXml {
            document: self.document,
            filename: self.filename.trim().to_owned(),
            key_only: self.key_only,
        });
        ui.close_current_popup();
    }

    fn draw_options_modal(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.options_requested) {
            ui.open_popup(OPTIONS_TITLE);
        }
        let Some(_popup) = ui.modal_dialog(OPTIONS_TITLE) else {
            return;
        };
        ui.plain_text("Parameters to export:");
        self.draw_options_radios(ui);
        self.draw_options_buttons(ui);
    }

    fn draw_options_radios(&mut self, ui: &Ui) {
        if ui.radio_row("All Parameters", !self.draft_key_only) {
            self.draft_key_only = false;
        }
        if ui.radio_row("Key Parameters Only", self.draft_key_only) {
            self.draft_key_only = true;
        }
    }

    fn draw_options_buttons(&mut self, ui: &Ui) {
        if crate::widget_abi::button(ui, "OK", [0., 0.]) {
            self.key_only = self.draft_key_only;
            ui.close_current_popup();
        }
        ui.same_line();
        if crate::widget_abi::button(ui, "Cancel", [0., 0.])
            || ui.is_key_pressed_no_repeat(Key::Escape)
        {
            ui.close_current_popup();
        }
    }
}

pub(super) fn draw_parameter_section(
    ui: &Ui,
    (title, section_kind): (&str, &str),
    snapshot: &GuiParameterSnapshot,
    filter: &str,
    drafts: &mut GuiParameterDrafts,
    actions: &mut Vec<GuiParameterAction>,
) {
    ui.separator();
    ui.plain_text(title);
    let rows: Vec<_> = snapshot
        .rows
        .iter()
        .filter(|r| row_in_section(r, section_kind, filter))
        .collect();
    if rows.is_empty() {
        return ui.plain_text("(none)");
    }
    draw_parameter_table(ui, (title, snapshot.document), &rows, drafts, actions);
}

fn draw_parameter_table(
    ui: &Ui,
    (title, document): (&str, u64),
    rows: &[&crate::GuiParameterRow],
    drafts: &mut GuiParameterDrafts,
    actions: &mut Vec<GuiParameterAction>,
) {
    let height = ui.frame_height_with_spacing() * (rows.len().min(4) + 1) as f32;
    let flags =
        TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SCROLL_Y | TableFlags::RESIZABLE;
    let table = crate::widget_abi::begin_table_with_sizing(ui, title, 10, flags, [0., height], 0.);
    if let Some(_table) = table {
        setup_parameter_columns(ui);
        draw_headers(ui);
        for row in rows {
            super::rows::draw_parameter_row(ui, document, row, drafts, actions);
        }
    }
}

fn setup_parameter_columns(ui: &Ui) {
    for column in COLUMNS {
        if column == "Equation" {
            let mut setup = TableColumnSetup::new(column);
            setup.flags = TableColumnFlags::WIDTH_STRETCH;
            setup.init_width_or_weight = 1.5;
            ui.table_setup_column_with(setup);
        } else {
            ui.table_setup_column(column);
        }
    }
    ui.table_setup_scroll_freeze(0, 1);
}

/// The titles stay in view, and a screen reader can read them.
fn draw_headers(ui: &Ui) {
    ui.table_next_row_with_flags(TableRowFlags::HEADERS);
    for column in COLUMNS {
        if ui.table_next_column() {
            ui.table_header(column);
            record_last_item(ui, GuiAccessibleRole::StaticText, column, true);
        }
    }
}

fn row_in_section(row: &GuiParameterRow, section_kind: &str, filter: &str) -> bool {
    let info = &row.detail.parameter_info;
    let in_section = match section_kind {
        "user" => info.kind == "user",
        "reference" => info.kind == "reference",
        _ => info.kind != "user" && info.kind != "reference",
    };
    in_section
        && [&info.name, &info.expression, &row.detail.comment]
            .iter()
            .any(|text| text.to_lowercase().contains(filter))
}
