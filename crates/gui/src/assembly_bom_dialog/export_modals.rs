// SPDX-License-Identifier: GPL-2.0-only
//! Transient modal dialogs for Export Bill of Materials, BOM Export save window, and export options.
use super::AssemblyBomDialog;
use imgui::Ui;
use oblikovati_model::assembly_bom::{
    BomExportFileFormat, BomExportOptions, BomViewTab, StructuredLevel,
};

pub(super) const EXPORT_BOM_TITLE: &str = "Export Bill of Materials";
pub(super) const BOM_EXPORT_SAVE_TITLE: &str = "BOM Export";
pub(super) const BOM_EXPORT_OPTIONS_TITLE: &str = "BOM Export Options";

#[derive(Default)]
pub(super) struct BomExportModals {
    export_bom: Option<ExportBomState>,
    save_window: Option<BomExportSaveState>,
    options: Option<BomExportOptionsState>,
}

struct ExportBomState {
    just_opened: bool,
    view: BomViewTab,
    export_all_levels: bool,
}

struct BomExportSaveState {
    just_opened: bool,
    file_name: String,
    format: BomExportFileFormat,
    table_name: String,
}

struct BomExportOptionsState {
    just_opened: bool,
    draft: BomExportOptions,
}

impl BomExportModals {
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    pub(super) fn open_export_bom(
        &mut self,
        active_tab: BomViewTab,
        structured_enabled: bool,
        parts_only_enabled: bool,
        structured_level: StructuredLevel,
    ) {
        let view = match active_tab {
            BomViewTab::PartsOnly if parts_only_enabled => BomViewTab::PartsOnly,
            BomViewTab::Structured if structured_enabled => BomViewTab::Structured,
            _ if structured_enabled => BomViewTab::Structured,
            _ => BomViewTab::PartsOnly,
        };
        self.export_bom = Some(ExportBomState {
            just_opened: true,
            view,
            export_all_levels: structured_level == StructuredLevel::AllLevels,
        });
    }
}

pub(super) fn draw_export_modals(ui: &Ui, dialog: &mut AssemblyBomDialog) {
    draw_export_bom(ui, dialog);
    draw_save_window(ui, dialog);
}

fn draw_export_bom(ui: &Ui, dialog: &mut AssemblyBomDialog) {
    let Some(state) = dialog.export_modals.export_bom.as_mut() else {
        return;
    };
    if state.just_opened {
        ui.open_popup(EXPORT_BOM_TITLE);
        state.just_opened = false;
    }
    let structured_enabled = dialog.structured_enabled;
    let parts_only_enabled = dialog.parts_only_enabled;
    let structured_all_levels = dialog.structured_props.level == StructuredLevel::AllLevels;
    let mut confirm = false;
    let mut cancel = false;
    ui.modal_popup_config(EXPORT_BOM_TITLE)
        .always_auto_resize(true)
        .build(|| {
            crate::accessibility::record_dialog(ui, EXPORT_BOM_TITLE);
            ui.text("View to Export");
            ui.same_line();
            ui.set_next_item_width(150.);
            let view_label = state.view.base_label();
            if let Some(_combo) = ui.begin_combo("##bom-export-view", view_label) {
                if structured_enabled {
                    let chosen = ui
                        .selectable_config("Structured")
                        .selected(state.view == BomViewTab::Structured)
                        .build();
                    crate::accessibility::record_list_item(ui, "Structured", true);
                    if chosen {
                        state.view = BomViewTab::Structured;
                        state.export_all_levels = structured_all_levels;
                    }
                }
                if parts_only_enabled {
                    let chosen = ui
                        .selectable_config("Parts Only")
                        .selected(state.view == BomViewTab::PartsOnly)
                        .build();
                    crate::accessibility::record_list_item(ui, "Parts Only", true);
                    if chosen {
                        state.view = BomViewTab::PartsOnly;
                    }
                }
            } else {
                crate::accessibility::record_list_item(ui, view_label, true);
            }
            crate::accessibility::record_list_item(ui, "View to Export", true);
            ui.separator();
            let levels_disabled = state.view != BomViewTab::Structured;
            let all_en = !levels_disabled && structured_all_levels;
            let all_disabled = ui.begin_disabled(!all_en);
            if crate::accessibility::radio_button_bool(
                ui,
                "Export all levels",
                state.export_all_levels,
                all_en,
            ) {
                state.export_all_levels = true;
            }
            drop(all_disabled);
            let first_en = !levels_disabled && !structured_all_levels;
            let first_disabled = ui.begin_disabled(!first_en);
            if crate::accessibility::radio_button_bool(
                ui,
                "First level children only",
                !state.export_all_levels,
                first_en,
            ) {
                state.export_all_levels = false;
            }
            drop(first_disabled);
            ui.separator();
            let ok = ui.button("OK");
            crate::accessibility::record_button(ui, "OK", true);
            if ok {
                confirm = true;
                ui.close_current_popup();
            }
            ui.same_line();
            let cancel_btn = ui.button("Cancel");
            crate::accessibility::record_button(ui, "Cancel", true);
            if cancel_btn {
                cancel = true;
                ui.close_current_popup();
            }
        });
    if confirm {
        dialog.export_modals.export_bom = None;
        dialog.export_modals.save_window = Some(BomExportSaveState {
            just_opened: true,
            file_name: "assembly-bom.xlsx".into(),
            format: BomExportFileFormat::SpreadsheetWorkbook,
            table_name: "BOM".into(),
        });
    } else if cancel {
        dialog.export_modals.export_bom = None;
    }
}

fn draw_save_window(ui: &Ui, dialog: &mut AssemblyBomDialog) {
    let Some(state) = dialog.export_modals.save_window.as_mut() else {
        return;
    };
    if state.just_opened {
        ui.open_popup(BOM_EXPORT_SAVE_TITLE);
        state.just_opened = false;
    }
    let mut close_save = false;
    let mut format = state.format;
    let mut file_name = state.file_name.clone();
    let mut table_name = state.table_name.clone();
    ui.modal_popup_config(BOM_EXPORT_SAVE_TITLE)
        .always_auto_resize(true)
        .build(|| {
            crate::accessibility::record_dialog(ui, BOM_EXPORT_SAVE_TITLE);
            ui.text("File name");
            ui.same_line();
            ui.set_next_item_width(240.);
            ui.input_text("##bom-export-filename", &mut file_name)
                .build();
            crate::accessibility::record_input(ui, "File name", true);

            ui.text("Save as type");
            ui.same_line();
            ui.set_next_item_width(240.);
            let format_label = format.label();
            if let Some(_combo) = ui.begin_combo("##bom-export-type", format_label) {
                for candidate in BomExportFileFormat::ALL {
                    let chosen = ui
                        .selectable_config(candidate.label())
                        .selected(format == candidate)
                        .build();
                    crate::accessibility::record_list_item(ui, candidate.label(), true);
                    if chosen {
                        format = candidate;
                    }
                }
            } else {
                crate::accessibility::record_list_item(ui, format_label, true);
            }
            crate::accessibility::record_list_item(ui, "Save as type", true);

            let is_spreadsheet = format.supports_spreadsheet_options();
            let table_disabled = ui.begin_disabled(!is_spreadsheet);
            ui.text("Table Name");
            ui.same_line();
            ui.set_next_item_width(140.);
            ui.input_text("##bom-export-table-name", &mut table_name)
                .build();
            crate::accessibility::record_input(ui, "Table Name", is_spreadsheet);
            drop(table_disabled);

            ui.separator();
            let opts = ui.button("Options");
            crate::accessibility::record_button(ui, "Options", true);
            if opts {
                dialog.export_modals.options = Some(BomExportOptionsState {
                    just_opened: true,
                    draft: dialog.export_options_saved.clone(),
                });
            }
            ui.same_line();
            let save = ui.button("Save");
            crate::accessibility::record_button(ui, "Save", true);
            if save {
                close_save = true;
                ui.close_current_popup();
            }
            ui.same_line();
            let cancel_btn = ui.button("Cancel");
            crate::accessibility::record_button(ui, "Cancel", true);
            if cancel_btn {
                close_save = true;
                ui.close_current_popup();
            }
            draw_export_options(ui, dialog, is_spreadsheet);
        });
    if let Some(save) = dialog.export_modals.save_window.as_mut() {
        save.format = format;
        save.file_name = file_name;
        save.table_name = table_name;
    }
    if close_save {
        dialog.export_modals.save_window = None;
        dialog.export_modals.options = None;
    }
}

fn draw_export_options(ui: &Ui, dialog: &mut AssemblyBomDialog, is_spreadsheet: bool) {
    let Some(state) = dialog.export_modals.options.as_mut() else {
        return;
    };
    if state.just_opened {
        ui.open_popup(BOM_EXPORT_OPTIONS_TITLE);
        state.just_opened = false;
    }
    let mut confirm = false;
    let mut cancel = false;
    ui.modal_popup_config(BOM_EXPORT_OPTIONS_TITLE)
        .always_auto_resize(true)
        .build(|| {
            crate::accessibility::record_dialog(ui, BOM_EXPORT_OPTIONS_TITLE);
            ui.text("Columns to Export");
            for (column, checked) in &mut state.draft.columns {
                crate::accessibility::checkbox(ui, column.label(), checked, true);
            }
            ui.separator();
            let sheet_disabled = ui.begin_disabled(!is_spreadsheet);
            crate::accessibility::checkbox(
                ui,
                "Apply cell formatting",
                &mut state.draft.apply_cell_formatting,
                is_spreadsheet,
            );
            crate::accessibility::checkbox(
                ui,
                "Force cell to Text",
                &mut state.draft.force_cell_to_text,
                is_spreadsheet,
            );
            crate::accessibility::checkbox(
                ui,
                "Autofit column width",
                &mut state.draft.autofit_column_width,
                is_spreadsheet,
            );
            ui.text("Starting cell");
            ui.same_line();
            ui.set_next_item_width(80.);
            ui.input_text("##bom-starting-cell", &mut state.draft.starting_cell)
                .build();
            let cell_label = format!("Starting cell: {}", state.draft.starting_cell);
            crate::accessibility::record_input(ui, &cell_label, is_spreadsheet);
            ui.text("Template");
            ui.same_line();
            ui.set_next_item_width(180.);
            ui.input_text("##bom-template-path", &mut state.draft.template_path)
                .build();
            crate::accessibility::record_input(ui, "Template", is_spreadsheet);
            ui.same_line();
            let _ = ui.button("Browse...");
            crate::accessibility::record_button(ui, "Browse...", is_spreadsheet);
            drop(sheet_disabled);
            ui.separator();
            let ok = ui.button("OK");
            crate::accessibility::record_button(ui, "OK", true);
            if ok {
                confirm = true;
                ui.close_current_popup();
            }
            ui.same_line();
            let cancel_btn = ui.button("Cancel");
            crate::accessibility::record_button(ui, "Cancel", true);
            if cancel_btn {
                cancel = true;
                ui.close_current_popup();
            }
        });
    if confirm && let Some(done) = dialog.export_modals.options.take() {
        dialog.export_options_saved = done.draft;
    } else if cancel {
        dialog.export_modals.options = None;
    }
}
