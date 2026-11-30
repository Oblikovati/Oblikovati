// SPDX-License-Identifier: GPL-2.0-only
//! Transient modal dialogs for BOM Sort, Add Custom Property Columns, and XML customization.
use super::AssemblyBomDialog;
use super::modals::ModalState;
use imgui::Ui;
use oblikovati_model::assembly_bom::{
    BomColumnId, BomCustomPropertyColumn, BomCustomPropertyType, BomSortDirection,
};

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
                    if ui
                        .selectable_config("None")
                        .selected(state.draft.keys[index].column.is_none())
                        .build()
                    {
                        state.draft.keys[index].column = None;
                    }
                    for col in &columns {
                        if ui
                            .selectable_config(col.label())
                            .selected(state.draft.keys[index].column.as_ref() == Some(col))
                            .build()
                        {
                            state.draft.keys[index].column = Some(col.clone());
                            state.draft.keys[index].direction = BomSortDirection::Ascending;
                        }
                    }
                }
                ui.same_line();
                let disabled = ui.begin_disabled(state.draft.keys[index].column.is_none());
                let asc_id = format!("Ascending##bom-sort-asc-{index}");
                let desc_id = format!("Descending##bom-sort-desc-{index}");
                if ui.radio_button_bool(
                    &asc_id,
                    state.draft.keys[index].direction == BomSortDirection::Ascending,
                ) {
                    state.draft.keys[index].direction = BomSortDirection::Ascending;
                }
                ui.same_line();
                if ui.radio_button_bool(
                    &desc_id,
                    state.draft.keys[index].direction == BomSortDirection::Descending,
                ) {
                    state.draft.keys[index].direction = BomSortDirection::Descending;
                }
                drop(disabled);
            }
            ui.separator();
            if ui.button("OK") {
                confirm = true;
                ui.close_current_popup();
            }
            ui.same_line();
            if ui.button("Cancel") {
                cancel = true;
                ui.close_current_popup();
            }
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
            ui.text("Property Name");
            ui.same_line_with_pos(200.);
            ui.text("Data Type");
            ui.separator();
            for (index, row) in state.draft.iter_mut().enumerate() {
                ui.set_next_item_width(180.);
                let name_id = format!("##custom-prop-name-{index}");
                ui.input_text(&name_id, &mut row.name).build();
                ui.same_line_with_pos(200.);
                ui.set_next_item_width(110.);
                let type_id = format!("##custom-prop-type-{index}");
                if let Some(_combo) = ui.begin_combo(&type_id, row.data_type.label()) {
                    for kind in BomCustomPropertyType::ALL {
                        if ui
                            .selectable_config(kind.label())
                            .selected(row.data_type == kind)
                            .build()
                        {
                            row.data_type = kind;
                        }
                    }
                }
            }
            if ui.button("<Click to add iProperty Column>") {
                state.draft.push(BomCustomPropertyColumn::default());
            }
            ui.separator();
            if ui.button("OK") {
                confirm = true;
                ui.close_current_popup();
            }
            ui.same_line();
            if ui.button("Cancel") {
                cancel = true;
                ui.close_current_popup();
            }
            ui.same_line();
            let _ = ui.button("Help");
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
            ui.text("File name:");
            ui.same_line();
            ui.set_next_item_width(240.);
            ui.input_text("##bom-xml-file", &mut state.draft).build();
            ui.text("Files of type: XML Files (*.xml)");
            ui.separator();
            if ui.button(confirm_label) {
                close = true;
                ui.close_current_popup();
            }
            ui.same_line();
            if ui.button("Cancel") {
                close = true;
                ui.close_current_popup();
            }
        });
    if close {
        *slot = None;
    }
}
