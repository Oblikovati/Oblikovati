// SPDX-License-Identifier: GPL-2.0-only
//! Secondary modal dialogs for Create In-Place Component: Open Template, Save As, and empty-name alert.
use super::{AssemblyInPlaceDialog, TemplateChoice};
use crate::{GuiTemplateFolder, GuiTemplateUnits};
use imgui::Ui;
use oblikovati_model::assembly_in_place::EMPTY_COMPONENT_NAME_MESSAGE;

pub(super) const EMPTY_NAME_MODAL_TITLE: &str = "Create In-Place Component##empty-name";
pub(super) const OPEN_TEMPLATE_MODAL_TITLE: &str = "Open Template";
pub(super) const SAVE_AS_MODAL_TITLE: &str = "Save As";

const TEMPLATE_CATEGORIES: [&str; 4] = ["Default", "English", "Metric", "Mold Design"];

pub(super) fn draw_modals(ui: &Ui, dialog: &mut AssemblyInPlaceDialog) {
    draw_empty_name_modal(ui, dialog);
    draw_open_template_modal(ui, dialog);
    draw_save_as_modal(ui, dialog);
}

fn draw_empty_name_modal(ui: &Ui, dialog: &mut AssemblyInPlaceDialog) {
    if dialog.open_empty_name_modal {
        dialog.open_empty_name_modal = false;
        ui.open_popup(EMPTY_NAME_MODAL_TITLE);
    }
    if let Some(_modal) = ui
        .modal_popup_config(EMPTY_NAME_MODAL_TITLE)
        .always_auto_resize(true)
        .begin_popup()
    {
        draw_empty_name_modal_body(ui, dialog);
    }
}

fn draw_empty_name_modal_body(ui: &Ui, dialog: &mut AssemblyInPlaceDialog) {
    crate::accessibility::record_dialog(ui, EMPTY_NAME_MODAL_TITLE);
    ui.text(EMPTY_COMPONENT_NAME_MESSAGE);
    let role = crate::accessibility::GuiAccessibleRole::StaticText;
    crate::accessibility::record_last_item(ui, role, EMPTY_COMPONENT_NAME_MESSAGE, true);
    ui.spacing();
    let ok = ui.button_with_size("OK", [80., 0.]);
    crate::accessibility::record_button(ui, "OK", true);
    if ok {
        dialog.empty_name_modal_open = false;
        ui.close_current_popup();
    }
    ui.same_line();
    let _ = ui.button_with_size("Help", [80., 0.]);
    crate::accessibility::record_button(ui, "Help", true);
}

fn draw_open_template_modal(ui: &Ui, dialog: &mut AssemblyInPlaceDialog) {
    if dialog.open_template_browser {
        dialog.open_template_browser = false;
        ui.open_popup(OPEN_TEMPLATE_MODAL_TITLE);
    }
    if let Some(_modal) = ui
        .modal_popup_config(OPEN_TEMPLATE_MODAL_TITLE)
        .always_auto_resize(true)
        .begin_popup()
    {
        crate::accessibility::record_dialog(ui, OPEN_TEMPLATE_MODAL_TITLE);
        if let Some(_bar) = ui.tab_bar("##in-place-template-categories") {
            for (index, label) in TEMPLATE_CATEGORIES.iter().enumerate() {
                if let Some(_tab) = ui.tab_item(label)
                    && dialog.template_browser_category != index
                {
                    dialog.template_browser_category = index;
                    dialog.template_browser_selected = None;
                }
            }
        }
        let matching: Vec<(usize, TemplateChoice)> = dialog
            .templates
            .iter()
            .enumerate()
            .filter(|(_, item)| matches_category(item.folder, dialog.template_browser_category))
            .map(|(idx, item)| (idx, item.clone()))
            .collect();
        ui.child_window("##template-tiles")
            .size([440., 180.])
            .border(true)
            .build(|| {
                if matching.is_empty() {
                    ui.text_disabled("No component templates in this category.");
                } else {
                    for (idx, item) in &matching {
                        let selected = dialog.template_browser_selected == Some(*idx);
                        let label = format!("{}##tpl-tile-{idx}", item.display_tile);
                        let chosen = ui.selectable_config(&label).selected(selected).build();
                        crate::accessibility::record_list_item(ui, &item.display_tile, true);
                        if chosen {
                            dialog.template_browser_selected = Some(*idx);
                        }
                    }
                }
            });
        ui.spacing();
        let ok_enabled = dialog.template_browser_selected.is_some();
        let disabled = ui.begin_disabled(!ok_enabled);
        let ok = ui.button_with_size("OK##template-ok", [80., 0.]);
        crate::accessibility::record_button(ui, "OK", ok_enabled);
        if ok {
            if let Some(index) = dialog.template_browser_selected {
                dialog.apply_template_selection(index);
            }
            dialog.template_browser_open = false;
            ui.close_current_popup();
        }
        drop(disabled);
        ui.same_line();
        let cancel = ui.button_with_size("Cancel##template-cancel", [80., 0.]);
        crate::accessibility::record_button(ui, "Cancel", true);
        if cancel {
            dialog.template_browser_open = false;
            ui.close_current_popup();
        }
    }
}

fn draw_save_as_modal(ui: &Ui, dialog: &mut AssemblyInPlaceDialog) {
    if dialog.open_save_as {
        dialog.open_save_as = false;
        ui.open_popup(SAVE_AS_MODAL_TITLE);
    }
    if let Some(_modal) = ui
        .modal_popup_config(SAVE_AS_MODAL_TITLE)
        .always_auto_resize(true)
        .begin_popup()
    {
        crate::accessibility::record_dialog(ui, SAVE_AS_MODAL_TITLE);
        ui.text("Save in:");
        ui.same_line();
        ui.set_next_item_width(320.);
        ui.input_text("##save-as-location", &mut dialog.save_as_location)
            .build();
        crate::accessibility::record_input(ui, "Save in", true);
        ui.child_window("##save-as-file-list")
            .size([400., 120.])
            .border(true)
            .build(|| {
                let entries = list_directory_entries(&dialog.save_as_location);
                if entries.is_empty() {
                    ui.text_disabled("(empty folder)");
                } else {
                    for entry in entries {
                        ui.text(entry);
                    }
                }
            });
        ui.text("File name:");
        ui.same_line();
        ui.set_next_item_width(310.);
        ui.input_text("##save-as-filename", &mut dialog.save_as_filename)
            .build();
        crate::accessibility::record_input(ui, "File name", true);
        let file_type = match dialog.selected_template_kind() {
            oblikovati_model::assembly_in_place::InPlaceComponentKind::Assembly => {
                "Oblikovati Assembly Files (*.oad)"
            }
            _ => "Oblikovati Part Files (*.opd)",
        };
        ui.text(format!("Save as type: {file_type}"));
        ui.spacing();
        let save = ui.button_with_size("Save##save-as-ok", [80., 0.]);
        crate::accessibility::record_button(ui, "Save", true);
        if save {
            let trimmed_dir = dialog.save_as_location.trim();
            if !trimmed_dir.is_empty() {
                dialog.location = trimmed_dir.to_owned();
            }
            let trimmed_name = dialog.save_as_filename.trim();
            if !trimmed_name.is_empty() {
                dialog.component_name = trimmed_name.to_owned();
            }
            dialog.save_as_open = false;
            ui.close_current_popup();
        }
        ui.same_line();
        let cancel = ui.button_with_size("Cancel##save-as-cancel", [80., 0.]);
        crate::accessibility::record_button(ui, "Cancel", true);
        if cancel {
            dialog.save_as_open = false;
            ui.close_current_popup();
        }
    }
}

fn matches_category(folder: GuiTemplateFolder, category: usize) -> bool {
    match category {
        0 => true,
        1 => folder == GuiTemplateFolder::Units(GuiTemplateUnits::Inch),
        2 => folder == GuiTemplateFolder::Units(GuiTemplateUnits::Metric),
        _ => false,
    }
}

fn list_directory_entries(dir: &str) -> Vec<String> {
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = read_dir
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

pub(super) fn fallback_sheet_metal_template_path(part_tpl: &str) -> String {
    let target = std::env::temp_dir().join("oblikovati-sheet-metal-template.opd");
    let sub_type = oblikovati_api::types::SUB_TYPE_SHEET_METAL_PART.0;
    let body = format!(
        "schemaVersion: 3\ndocumentType: 1\nsubType: \"{sub_type}\"\ndisplayName: Sheet Metal (mm)\npartModelStates:\n  members:\n    - id: 1\n      name: Primary\n  active: 1\n  scope: SingleMember\nmodel:\n  properties: []\n"
    );
    if std::fs::write(&target, body).is_ok() {
        return target.to_string_lossy().into_owned();
    }
    part_tpl.to_owned()
}

pub(super) fn fallback_template_path(file_name: &str) -> String {
    let rel = std::path::Path::new("packaging/resources/templates").join(file_name);
    if let Ok(canon) = std::fs::canonicalize(&rel) {
        return canon.to_string_lossy().into_owned();
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors() {
            let candidate = ancestor
                .join("packaging/resources/templates")
                .join(file_name);
            if candidate.exists() {
                return candidate.to_string_lossy().into_owned();
            }
        }
    }
    String::new()
}
