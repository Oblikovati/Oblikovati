// SPDX-License-Identifier: GPL-2.0-only
//! Model State Table modal dialog for managing per-member properties and columns (#4429).

use super::operation_dialogs::modal_frame::ModalFrame;
use super::view_models::part_views::GuiModelStateMembers;
use crate::accessible_controls::AccessibleControls;
use imgui::{InputTextFlags, Key, MouseButton, Ui};
use std::collections::BTreeMap;

const DIALOG_SIZE: [f32; 2] = [620., 420.];
const DIALOG_BUTTON: [f32; 2] = [80., 0.];
const LIST_HEIGHT: f32 = 110.;
const GRID_HEIGHT: f32 = 150.;
const SUMMARY_PROPERTIES: &[&str] = &["Category", "Comments", "Title", "Author"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TableCategory {
    #[default]
    Parameters,
    Properties,
    Suppression,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ModelStateTableStore {
    pub columns: Vec<String>,
    pub cells: BTreeMap<(u64, String), String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EditingCell {
    pub member_id: u64,
    pub column: String,
    pub buffer: String,
    pub focus_next: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModelStateTableDraft {
    pub is_new: bool,
    pub category: TableCategory,
    pub available_selected: Option<String>,
    pub chosen_selected: Option<String>,
    pub columns: Vec<String>,
    pub members: Vec<(u64, String, bool)>,
    pub cells: BTreeMap<(u64, String), String>,
    pub editing: Option<EditingCell>,
}

impl ModelStateTableDraft {
    pub(crate) fn open_from(store: &ModelStateTableStore, states: &GuiModelStateMembers) -> Self {
        let members = states
            .list()
            .iter()
            .map(|m| (m.id, m.name.clone(), m.id == states.active_id))
            .collect();
        Self {
            is_new: true,
            category: TableCategory::Parameters,
            available_selected: None,
            chosen_selected: None,
            columns: store.columns.clone(),
            members,
            cells: store.cells.clone(),
            editing: None,
        }
    }

    pub(crate) fn commit_into(&self, store: &mut ModelStateTableStore) {
        store.columns = self.columns.clone();
        store.cells = self.cells.clone();
    }

    pub(crate) fn add_selected_property(&mut self) {
        let Some(prop) = self.available_selected.take() else {
            return;
        };
        if !self.columns.contains(&prop) {
            self.columns.push(prop);
        }
    }

    pub(crate) fn remove_selected_property(&mut self) {
        let Some(prop) = self.chosen_selected.take() else {
            return;
        };
        self.columns.retain(|c| c != &prop);
    }

    fn start_cell_edit(&mut self, member_id: u64, col: &str) {
        let current = self
            .cells
            .get(&(member_id, col.to_owned()))
            .cloned()
            .unwrap_or_default();
        let mut buffer = String::with_capacity(128);
        buffer.push_str(&current);
        self.editing = Some(EditingCell {
            member_id,
            column: col.to_owned(),
            buffer,
            focus_next: true,
        });
    }

    fn is_editing(&self, member_id: u64, col: &str) -> bool {
        self.editing
            .as_ref()
            .is_some_and(|e| e.member_id == member_id && e.column == col)
    }

    fn cell_value(&self, member_id: u64, col: &str) -> &str {
        self.cells
            .get(&(member_id, col.to_owned()))
            .map_or("", String::as_str)
    }

    fn commit_cell_edit(&mut self) {
        if let Some(edit) = self.editing.take() {
            self.cells
                .insert((edit.member_id, edit.column), edit.buffer);
        }
    }
}

pub(crate) fn draw_edit_scope_control(ui: &Ui, states: &GuiModelStateMembers, all: &mut bool) {
    if states.list().len() < 2 {
        return;
    }
    ui.same_line();
    if ui.small_toggle_button("Edit Scope###edit-scope", *all) {
        *all = !*all;
    }
    if ui.is_item_hovered() {
        let tip = if *all {
            "Edit Scope: All Members"
        } else {
            "Edit Scope: Single Member"
        };
        ui.tip_text(tip);
    }
}

pub(crate) fn step_model_state_table(
    ui: &Ui,
    table_dialog: &mut Option<ModelStateTableDraft>,
    table_store: &mut ModelStateTableStore,
) {
    let Some(draft) = table_dialog.as_mut() else {
        return;
    };
    if let Some(accepted) = draw_model_state_table_dialog(ui, draft) {
        if accepted {
            draft.commit_into(table_store);
        }
        *table_dialog = None;
    }
}

pub(crate) fn draw_model_state_table_dialog(
    ui: &Ui,
    draft: &mut ModelStateTableDraft,
) -> Option<bool> {
    let is_new = std::mem::take(&mut draft.is_new);
    ModalFrame {
        title: "Model State Table",
        size: DIALOG_SIZE,
        is_new,
    }
    .draw(ui, || draw_table_body(ui, draft))
}

fn draw_table_body(ui: &Ui, draft: &mut ModelStateTableDraft) -> Option<bool> {
    draw_category_tabs(ui, draft);
    ui.separator();
    draw_category_pane(ui, draft);
    ui.separator();
    draw_member_grid(ui, draft);
    ui.separator();
    draw_table_footer(ui, draft)
}

fn draw_category_tabs(ui: &Ui, draft: &mut ModelStateTableDraft) {
    let tabs = [
        (TableCategory::Parameters, "Parameters"),
        (TableCategory::Properties, "Properties"),
        (TableCategory::Suppression, "Suppression"),
    ];
    for (idx, (cat, label)) in tabs.into_iter().enumerate() {
        if idx > 0 {
            ui.same_line();
        }
        if ui.small_toggle_button(label, draft.category == cat) {
            draft.category = cat;
        }
    }
}

fn draw_category_pane(ui: &Ui, draft: &mut ModelStateTableDraft) {
    match draft.category {
        TableCategory::Properties => draw_properties_pane(ui, draft),
        TableCategory::Parameters => ui.muted_text("Parameters category"),
        TableCategory::Suppression => ui.muted_text("Suppression category"),
    }
}

fn draw_properties_pane(ui: &Ui, draft: &mut ModelStateTableDraft) {
    draw_available_properties(ui, draft);
    ui.same_line();
    draw_transfer_buttons(ui, draft);
    ui.same_line();
    draw_chosen_properties(ui, draft);
}

fn draw_available_properties(ui: &Ui, draft: &mut ModelStateTableDraft) {
    ui.child_window("##ms-avail-props")
        .size([220., LIST_HEIGHT])
        .border(true)
        .build(|| {
            ui.plain_text("Summary");
            for &prop in SUMMARY_PROPERTIES {
                if draft.columns.iter().any(|c| c == prop) {
                    continue;
                }
                let sel = draft.available_selected.as_deref() == Some(prop);
                if ui.choice_row_config(prop).selected(sel).build() {
                    draft.available_selected = Some(prop.to_owned());
                }
            }
        });
}

fn draw_transfer_buttons(ui: &Ui, draft: &mut ModelStateTableDraft) {
    ui.child_window("##ms-transfer")
        .size([96., LIST_HEIGHT])
        .border(false)
        .build(|| {
            let can_add = draft.available_selected.is_some();
            if disabled_button(ui, "Add >>", can_add) {
                draft.add_selected_property();
            }
            let can_rem = draft.chosen_selected.is_some();
            if disabled_button(ui, "<< Remove", can_rem) {
                draft.remove_selected_property();
            }
        });
}

fn disabled_button(ui: &Ui, label: &str, enabled: bool) -> bool {
    let pressed = {
        let _d = ui.begin_disabled(!enabled);
        crate::widget_abi::button(ui, label, [88., 0.])
    };
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::Button, label, enabled);
    pressed && enabled
}

fn draw_chosen_properties(ui: &Ui, draft: &mut ModelStateTableDraft) {
    ui.child_window("##ms-chosen-props")
        .size([220., LIST_HEIGHT])
        .border(true)
        .build(|| {
            ui.plain_text("Chosen Properties");
            let cols = draft.columns.clone();
            for col in cols {
                let sel = draft.chosen_selected.as_deref() == Some(col.as_str());
                let label = format!("Chosen: {col}###chosen-{col}");
                if ui.choice_row_config(&label).selected(sel).build() {
                    draft.chosen_selected = Some(col);
                }
            }
        });
}

fn draw_member_grid(ui: &Ui, draft: &mut ModelStateTableDraft) {
    ui.child_window("##ms-member-grid")
        .size([0., GRID_HEIGHT])
        .border(true)
        .build(|| {
            draw_grid_header(ui, &draft.columns);
            ui.separator();
            let members = draft.members.clone();
            let cols = draft.columns.clone();
            for (id, name, active) in members {
                draw_member_row(ui, draft, id, &name, active, &cols);
            }
        });
}

fn draw_grid_header(ui: &Ui, columns: &[String]) {
    ui.plain_text("Member");
    for col in columns {
        ui.same_line_with_spacing(0., 24.);
        ui.plain_text(format!("Column: {col}"));
    }
}

fn draw_member_row(
    ui: &Ui,
    draft: &mut ModelStateTableDraft,
    member_id: u64,
    name: &str,
    active: bool,
    columns: &[String],
) {
    let _id = ui.push_id(format!("ms-row-{member_id}"));
    let label = if active {
        format!("{name} (Active)")
    } else {
        name.to_owned()
    };
    ui.plain_text(&label);
    for col in columns {
        ui.same_line_with_spacing(0., 24.);
        draw_member_cell(ui, draft, member_id, name, col);
    }
}

fn draw_member_cell(
    ui: &Ui,
    draft: &mut ModelStateTableDraft,
    member_id: u64,
    member_name: &str,
    col: &str,
) {
    if draft.is_editing(member_id, col) {
        return draw_editing_cell(ui, draft);
    }
    let val = draft.cell_value(member_id, col);
    let label = format!("{member_name} {col}: {val}###cell-{member_id}-{col}");
    ui.choice_row_config(&label).size([140., 0.]).build();
    if ui.is_item_hovered() && ui.is_mouse_double_clicked(MouseButton::Left) {
        draft.start_cell_edit(member_id, col);
    }
}

fn draw_editing_cell(ui: &Ui, draft: &mut ModelStateTableDraft) {
    let Some(edit) = draft.editing.as_mut() else {
        return;
    };
    if std::mem::take(&mut edit.focus_next) {
        ui.set_keyboard_focus_here();
    }
    let esc = ui.is_key_pressed_no_repeat(Key::Escape);
    let flags = InputTextFlags::AUTO_SELECT_ALL | InputTextFlags::ENTER_RETURNS_TRUE;
    let entered = ui
        .input_text("##cell-edit", &mut edit.buffer)
        .flags(flags)
        .build();
    crate::accessibility::record_input(ui, "Cell Value", &edit.buffer, true);
    if esc {
        draft.editing = None;
    } else if entered {
        draft.commit_cell_edit();
    }
}

fn draw_table_footer(ui: &Ui, draft: &mut ModelStateTableDraft) -> Option<bool> {
    if crate::widget_abi::button(ui, "OK", DIALOG_BUTTON) {
        draft.commit_cell_edit();
        return Some(true);
    }
    ui.same_line();
    let esc = draft.editing.is_none() && ui.is_key_pressed_no_repeat(Key::Escape);
    let cancel = crate::widget_abi::button(ui, "Cancel", DIALOG_BUTTON) || esc;
    cancel.then_some(false)
}

#[cfg(test)]
#[path = "model_state_table_dialog_tests.rs"]
mod tests;
