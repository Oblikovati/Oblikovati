// SPDX-License-Identifier: GPL-2.0-only
//! Transient modal dialogs for BOM Sort, Add Custom Property Columns, and XML customization.
use super::AssemblyBomDialog;
use super::modals::ModalState;
use crate::declarative::view_models::assembly_bom::{
    BomColumnId, BomCustomPropertyColumn, BomCustomPropertyType, BomSortDirection,
};
use imgui::Ui;

pub(super) const SORT_TITLE: &str = "Sort";
pub(super) const CUSTOM_PROPS_TITLE: &str = "Add Custom Property Columns";
pub(super) const IMPORT_CUSTOMIZATION_TITLE: &str = "Import BOM Customization";
pub(super) const EXPORT_CUSTOMIZATION_TITLE: &str = "Export BOM Customization";

pub(super) fn draw_sort(ui: &Ui, dialog: &mut AssemblyBomDialog) {
    let columns = dialog.active_columns();
    let Some(state) = dialog.modals.sort.as_mut() else {
        return;
    };
    if state.just_opened {
        ui.open_popup(SORT_TITLE);
        state.just_opened = false;
    }
    let mut confirm = false;
    let mut cancel = false;
    ui.modal_popup_config(SORT_TITLE)
        .always_auto_resize(true)
        .build(|| {
            crate::accessibility::record_dialog(ui, SORT_TITLE);
            let labels = ["Sort by", "Then by", "Then by"];
            for (index, label) in labels.iter().enumerate() {
                ui.text(*label);
                ui.same_line();
                let current = state.draft.keys[index]
                    .column
                    .as_ref()
                    .map(BomColumnId::label)
                    .unwrap_or("None");
                ui.set_next_item_width(150.);
                let combo_id = format!("##bom-sort-key-{index}");
                if let Some(_combo) = ui.begin_combo_with_flags(
                    &combo_id,
                    current,
                    imgui::ComboBoxFlags::HEIGHT_LARGE,
                ) {
                    let none_chosen = ui
                        .selectable_config("None")
                        .selected(state.draft.keys[index].column.is_none())
                        .build();
                    crate::accessibility::record_list_item(ui, "None", true);
                    if none_chosen {
                        state.draft.keys[index].column = None;
                    }
                    for col in &columns {
                        let chosen = ui
                            .selectable_config(col.label())
                            .selected(state.draft.keys[index].column.as_ref() == Some(col))
                            .build();
                        crate::accessibility::record_list_item(ui, col.label(), true);
                        if chosen {
                            state.draft.keys[index].column = Some(col.clone());
                            state.draft.keys[index].direction = BomSortDirection::Ascending;
                        }
                    }
                } else {
                    crate::accessibility::record_list_item(ui, current, true);
                }
                crate::accessibility::record_list_item(ui, label, true);
                ui.same_line();
                let key_en = state.draft.keys[index].column.is_some();
                let disabled = ui.begin_disabled(!key_en);
                let asc_id = format!("Ascending##bom-sort-asc-{index}");
                let desc_id = format!("Descending##bom-sort-desc-{index}");
                if crate::accessibility::radio_button_bool(
                    ui,
                    &asc_id,
                    state.draft.keys[index].direction == BomSortDirection::Ascending,
                    key_en,
                ) {
                    state.draft.keys[index].direction = BomSortDirection::Ascending;
                }
                ui.same_line();
                if crate::accessibility::radio_button_bool(
                    ui,
                    &desc_id,
                    state.draft.keys[index].direction == BomSortDirection::Descending,
                    key_en,
                ) {
                    state.draft.keys[index].direction = BomSortDirection::Descending;
                }
                drop(disabled);
            }
            super::modals::draw_modal_ok_cancel(ui, &mut confirm, &mut cancel);
        });
    if confirm && let Some(done) = dialog.modals.sort.take() {
        dialog.sort_spec = done.draft;
        dialog.apply_sort_to_active();
    } else if cancel {
        dialog.modals.sort = None;
    }
}

pub(super) fn draw_custom_props(ui: &Ui, dialog: &mut AssemblyBomDialog) {
    let Some(state) = dialog.modals.custom_props.as_mut() else {
        return;
    };
    if state.just_opened {
        ui.open_popup(CUSTOM_PROPS_TITLE);
        state.just_opened = false;
    }
    let mut confirm = false;
    let mut cancel = false;
    ui.modal_popup_config(CUSTOM_PROPS_TITLE)
        .always_auto_resize(true)
        .build(|| {
            crate::accessibility::record_dialog(ui, CUSTOM_PROPS_TITLE);
            ui.text("Property Name");
            crate::accessibility::record_list_item(ui, "Property Name", true);
            ui.same_line_with_pos(200.);
            ui.text("Data Type");
            crate::accessibility::record_list_item(ui, "Data Type", true);
            ui.separator();
            for (index, row) in state.draft.iter_mut().enumerate() {
                ui.set_next_item_width(180.);
                let name_id = format!("##custom-prop-name-{index}");
                ui.input_text(&name_id, &mut row.name).build();
                crate::accessibility::record_input(ui, "Property Name", true);
                ui.same_line_with_pos(200.);
                ui.set_next_item_width(110.);
                let type_id = format!("##custom-prop-type-{index}");
                let dt_label = row.data_type.label();
                if let Some(_combo) = ui.begin_combo(&type_id, dt_label) {
                    for kind in BomCustomPropertyType::ALL {
                        let chosen = ui
                            .selectable_config(kind.label())
                            .selected(row.data_type == kind)
                            .build();
                        crate::accessibility::record_list_item(ui, kind.label(), true);
                        if chosen {
                            row.data_type = kind;
                        }
                    }
                } else {
                    crate::accessibility::record_list_item(ui, dt_label, true);
                }
                crate::accessibility::record_list_item(ui, "Data Type", true);
            }
            let add_clicked = ui.button("<Click to add iProperty Column>");
            crate::accessibility::record_button(ui, "<Click to add iProperty Column>", true);
            if add_clicked {
                state.draft.push(BomCustomPropertyColumn::default());
            }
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
            ui.same_line();
            let _ = ui.button("Help");
            crate::accessibility::record_button(ui, "Help", true);
        });
    if confirm && let Some(done) = dialog.modals.custom_props.take() {
        dialog.custom_columns = done
            .draft
            .into_iter()
            .filter(|col| !col.name.trim().is_empty())
            .collect();
    } else if cancel {
        dialog.modals.custom_props = None;
    }
}

pub(super) fn draw_customization_chooser(
    ui: &Ui,
    slot: &mut Option<ModalState<String>>,
    title: &str,
    confirm_label: &str,
) {
    let Some(state) = slot.as_mut() else {
        return;
    };
    if state.just_opened {
        ui.open_popup(title);
        state.just_opened = false;
    }
    let mut close = false;
    ui.modal_popup_config(title)
        .always_auto_resize(true)
        .build(|| {
            crate::accessibility::record_dialog(ui, title);
            ui.text("File name:");
            ui.same_line();
            ui.set_next_item_width(240.);
            ui.input_text("##bom-xml-file", &mut state.draft).build();
            crate::accessibility::record_input(ui, "File name", true);
            ui.text("Files of type: XML Files (*.xml)");
            crate::accessibility::record_list_item(ui, "Files of type: XML Files (*.xml)", true);
            ui.separator();
            let confirm_btn = ui.button(confirm_label);
            crate::accessibility::record_button(ui, confirm_label, true);
            if confirm_btn {
                close = true;
                ui.close_current_popup();
            }
            ui.same_line();
            let cancel_btn = ui.button("Cancel");
            crate::accessibility::record_button(ui, "Cancel", true);
            if cancel_btn {
                close = true;
                ui.close_current_popup();
            }
        });
    if close {
        *slot = None;
    }
}
