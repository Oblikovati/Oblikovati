// SPDX-License-Identifier: GPL-2.0-only
//! Transient modal dialogs for BOM view properties and item renumbering.
use super::AssemblyBomDialog;
use super::action_modals::{
    EXPORT_CUSTOMIZATION_TITLE, IMPORT_CUSTOMIZATION_TITLE, draw_custom_props,
    draw_customization_chooser, draw_sort,
};
use crate::declarative::view_models::assembly_bom::{
    BomAlphaCase, BomCustomPropertyColumn, BomNumberingKind, BomSortSpec, PartsOnlyViewProperties,
    StructuredLevel, StructuredViewProperties, renumber_rows,
};
use imgui::Ui;

pub(super) const STRUCTURED_PROPS_TITLE: &str = "Structured Properties";
pub(super) const PARTS_ONLY_PROPS_TITLE: &str = "Parts Only Properties";
pub(super) const RENUMBER_TITLE: &str = "Item Renumber";
pub(super) const RENUMBER_WARNING_TITLE: &str = "Item Renumber Warning";

#[derive(Default)]
pub(super) struct BomModals {
    structured_props: Option<ModalState<StructuredViewProperties>>,
    parts_only_props: Option<ModalState<PartsOnlyViewProperties>>,
    renumber: Option<ModalState<RenumberDraft>>,
    renumber_warning: Option<ModalState<String>>,
    pub(super) sort: Option<ModalState<BomSortSpec>>,
    pub(super) custom_props: Option<ModalState<Vec<BomCustomPropertyColumn>>>,
    import_xml: Option<ModalState<String>>,
    export_xml: Option<ModalState<String>>,
}

pub(super) struct ModalState<T> {
    pub(super) just_opened: bool,
    pub(super) draft: T,
}

impl<T> ModalState<T> {
    fn open(draft: T) -> Self {
        Self {
            just_opened: true,
            draft,
        }
    }
}

struct RenumberDraft {
    selected_rows_only: bool,
    start_value: String,
    increment: String,
}

impl BomModals {
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    pub(super) fn open_structured_props(&mut self, current: &StructuredViewProperties) {
        self.structured_props = Some(ModalState::open(current.clone()));
    }

    pub(super) fn open_parts_only_props(&mut self, current: &PartsOnlyViewProperties) {
        self.parts_only_props = Some(ModalState::open(current.clone()));
    }

    pub(super) fn open_renumber(&mut self) {
        self.renumber = Some(ModalState::open(RenumberDraft {
            selected_rows_only: false,
            start_value: "1".into(),
            increment: "1".into(),
        }));
    }

    pub(super) fn open_sort(&mut self, current: &BomSortSpec) {
        self.sort = Some(ModalState::open(current.clone()));
    }

    pub(super) fn open_custom_props(&mut self, current: &[BomCustomPropertyColumn]) {
        self.custom_props = Some(ModalState::open(current.to_vec()));
    }

    pub(super) fn open_import_customization(&mut self) {
        self.import_xml = Some(ModalState::open("bom-customization.xml".into()));
    }

    pub(super) fn open_export_customization(&mut self) {
        self.export_xml = Some(ModalState::open("bom-customization.xml".into()));
    }
}

pub(super) fn draw_modals(ui: &Ui, dialog: &mut AssemblyBomDialog) {
    draw_structured_props(ui, dialog);
    draw_parts_only_props(ui, dialog);
    draw_renumber(ui, dialog);
    draw_renumber_warning(ui, dialog);
    draw_sort(ui, dialog);
    draw_custom_props(ui, dialog);
    draw_customization_chooser(
        ui,
        &mut dialog.modals.import_xml,
        IMPORT_CUSTOMIZATION_TITLE,
        "Open",
    );
    draw_customization_chooser(
        ui,
        &mut dialog.modals.export_xml,
        EXPORT_CUSTOMIZATION_TITLE,
        "Save",
    );
}

fn draw_structured_props(ui: &Ui, dialog: &mut AssemblyBomDialog) {
    let Some(state) = dialog.modals.structured_props.as_mut() else {
        return;
    };
    if state.just_opened {
        ui.open_popup(STRUCTURED_PROPS_TITLE);
        state.just_opened = false;
    }
    let mut confirm = false;
    let mut cancel = false;
    ui.modal_popup_config(STRUCTURED_PROPS_TITLE)
        .always_auto_resize(true)
        .build(|| {
            crate::accessibility::record_dialog(ui, STRUCTURED_PROPS_TITLE);
            ui.text("Level");
            ui.same_line();
            ui.set_next_item_width(140.);
            let level_label = state.draft.level.label();
            if let Some(_combo) = ui.begin_combo("##structured-level", level_label) {
                for level in [StructuredLevel::FirstLevel, StructuredLevel::AllLevels] {
                    let chosen = ui
                        .selectable_config(level.label())
                        .selected(state.draft.level == level)
                        .build();
                    crate::accessibility::record_list_item(ui, level.label(), true);
                    if chosen {
                        state.draft.level = level;
                    }
                }
            } else {
                crate::accessibility::record_list_item(ui, level_label, true);
            }
            crate::accessibility::record_list_item(ui, "Level", true);
            if state.draft.level == StructuredLevel::FirstLevel {
                ui.text("Min. Digits");
                ui.same_line();
                ui.set_next_item_width(90.);
                let current = state.draft.min_digits.to_string();
                if let Some(_combo) = ui.begin_combo("##structured-min-digits", &current) {
                    for digit in 1..=8u8 {
                        let label = digit.to_string();
                        let chosen = ui
                            .selectable_config(&label)
                            .selected(state.draft.min_digits == digit)
                            .build();
                        crate::accessibility::record_list_item(ui, &label, true);
                        if chosen {
                            state.draft.min_digits = digit;
                        }
                    }
                } else {
                    crate::accessibility::record_list_item(ui, &current, true);
                }
                crate::accessibility::record_list_item(ui, "Min. Digits", true);
            } else {
                ui.text("Delimiter");
                ui.same_line();
                ui.set_next_item_width(90.);
                ui.input_text("##structured-delimiter", &mut state.draft.delimiter)
                    .build();
                crate::accessibility::record_input(ui, "Delimiter", true);
            }
            draw_modal_ok_cancel(ui, &mut confirm, &mut cancel);
        });
    if confirm && let Some(done) = dialog.modals.structured_props.take() {
        dialog.structured_props = done.draft;
        dialog.rebuild_structured();
    } else if cancel {
        dialog.modals.structured_props = None;
    }
}

fn draw_parts_only_props(ui: &Ui, dialog: &mut AssemblyBomDialog) {
    let Some(state) = dialog.modals.parts_only_props.as_mut() else {
        return;
    };
    if state.just_opened {
        ui.open_popup(PARTS_ONLY_PROPS_TITLE);
        state.just_opened = false;
    }
    let mut confirm = false;
    let mut cancel = false;
    ui.modal_popup_config(PARTS_ONLY_PROPS_TITLE)
        .always_auto_resize(true)
        .build(|| {
            crate::accessibility::record_dialog(ui, PARTS_ONLY_PROPS_TITLE);
            ui.text("Numbering");
            ui.same_line();
            ui.set_next_item_width(140.);
            let num_label = state.draft.numbering.label();
            if let Some(_combo) = ui.begin_combo("##parts-only-numbering", num_label) {
                for kind in [BomNumberingKind::Numeric, BomNumberingKind::Alpha] {
                    let chosen = ui
                        .selectable_config(kind.label())
                        .selected(state.draft.numbering == kind)
                        .build();
                    crate::accessibility::record_list_item(ui, kind.label(), true);
                    if chosen {
                        state.draft.numbering = kind;
                    }
                }
            } else {
                crate::accessibility::record_list_item(ui, num_label, true);
            }
            crate::accessibility::record_list_item(ui, "Numbering", true);
            if state.draft.numbering == BomNumberingKind::Numeric {
                ui.text("Min. Digits");
                ui.same_line();
                ui.set_next_item_width(90.);
                let current = state.draft.min_digits.to_string();
                if let Some(_combo) = ui.begin_combo("##parts-only-min-digits", &current) {
                    for digit in 1..=8u8 {
                        let label = digit.to_string();
                        let chosen = ui
                            .selectable_config(&label)
                            .selected(state.draft.min_digits == digit)
                            .build();
                        crate::accessibility::record_list_item(ui, &label, true);
                        if chosen {
                            state.draft.min_digits = digit;
                        }
                    }
                } else {
                    crate::accessibility::record_list_item(ui, &current, true);
                }
                crate::accessibility::record_list_item(ui, "Min. Digits", true);
            } else {
                ui.text("Case");
                ui.same_line();
                ui.set_next_item_width(110.);
                let case_label = state.draft.alpha_case.label();
                if let Some(_combo) = ui.begin_combo("##parts-only-case", case_label) {
                    for case in [BomAlphaCase::Upper, BomAlphaCase::Lower] {
                        let chosen = ui
                            .selectable_config(case.label())
                            .selected(state.draft.alpha_case == case)
                            .build();
                        crate::accessibility::record_list_item(ui, case.label(), true);
                        if chosen {
                            state.draft.alpha_case = case;
                        }
                    }
                } else {
                    crate::accessibility::record_list_item(ui, case_label, true);
                }
                crate::accessibility::record_list_item(ui, "Case", true);
            }
            draw_modal_ok_cancel(ui, &mut confirm, &mut cancel);
        });
    if confirm && let Some(done) = dialog.modals.parts_only_props.take() {
        // Changing numbering mode updates the view configuration without renumbering existing rows.
        dialog.parts_only_props = done.draft;
    } else if cancel {
        dialog.modals.parts_only_props = None;
    }
}

pub(super) fn draw_modal_ok_cancel(ui: &Ui, confirm: &mut bool, cancel: &mut bool) {
    ui.separator();
    let ok = ui.button("OK");
    crate::accessibility::record_button(ui, "OK", true);
    if ok {
        *confirm = true;
        ui.close_current_popup();
    }
    ui.same_line();
    let cancel_btn = ui.button("Cancel");
    crate::accessibility::record_button(ui, "Cancel", true);
    if cancel_btn {
        *cancel = true;
        ui.close_current_popup();
    }
}

fn draw_renumber(ui: &Ui, dialog: &mut AssemblyBomDialog) {
    let Some(state) = dialog.modals.renumber.as_mut() else {
        return;
    };
    if state.just_opened {
        ui.open_popup(RENUMBER_TITLE);
        state.just_opened = false;
    }
    let mut confirm = false;
    let mut cancel = false;
    ui.modal_popup_config(RENUMBER_TITLE)
        .always_auto_resize(true)
        .build(|| {
            crate::accessibility::record_dialog(ui, RENUMBER_TITLE);
            if crate::accessibility::radio_button_bool(
                ui,
                "All Rows",
                !state.draft.selected_rows_only,
                true,
            ) {
                state.draft.selected_rows_only = false;
            }
            ui.same_line();
            if crate::accessibility::radio_button_bool(
                ui,
                "Selected Rows",
                state.draft.selected_rows_only,
                true,
            ) {
                state.draft.selected_rows_only = true;
            }
            ui.text("Start value");
            ui.same_line();
            ui.set_next_item_width(100.);
            ui.input_text("##renumber-start", &mut state.draft.start_value)
                .build();
            crate::accessibility::record_input(ui, "Start value", true);
            ui.text("Increment");
            ui.same_line();
            ui.set_next_item_width(100.);
            ui.input_text("##renumber-increment", &mut state.draft.increment)
                .build();
            crate::accessibility::record_input(ui, "Increment", true);
            draw_modal_ok_cancel(ui, &mut confirm, &mut cancel);
        });
    if confirm && let Some(done) = dialog.modals.renumber.take() {
        let selected = done
            .draft
            .selected_rows_only
            .then(|| dialog.selected_cell.as_ref().map(|(row, _)| *row))
            .flatten();
        let props = dialog.parts_only_props.clone();
        let result = renumber_rows(
            dialog.active_rows_mut(),
            selected,
            &props,
            &done.draft.start_value,
            &done.draft.increment,
        );
        if let Err(error) = result {
            dialog.modals.renumber_warning = Some(ModalState::open(error));
        } else {
            dialog.sync_formula_bar();
        }
    } else if cancel {
        dialog.modals.renumber = None;
    }
}

fn draw_renumber_warning(ui: &Ui, dialog: &mut AssemblyBomDialog) {
    let Some(state) = dialog.modals.renumber_warning.as_mut() else {
        return;
    };
    if state.just_opened {
        ui.open_popup(RENUMBER_WARNING_TITLE);
        state.just_opened = false;
    }
    let mut ack = false;
    ui.modal_popup_config(RENUMBER_WARNING_TITLE)
        .always_auto_resize(true)
        .build(|| {
            crate::accessibility::record_dialog(ui, RENUMBER_WARNING_TITLE);
            ui.text_wrapped(&state.draft);
            ui.separator();
            let ok = ui.button("OK");
            crate::accessibility::record_button(ui, "OK", true);
            if ok {
                ack = true;
                ui.close_current_popup();
            }
        });
    if ack {
        dialog.modals.renumber_warning = None;
    }
}
