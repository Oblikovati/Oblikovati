// SPDX-License-Identifier: GPL-2.0-only
//! Column Chooser gives the order of the columns, and Column Width the width of one.

use super::Table;
use super::fields::text;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::rows::button;
use crate::declarative::view_models::drawing::GuiTableColumnDefinition as Column;
use imgui::Ui;

const LIST: [f32; 2] = [230., 210.];

pub(super) struct ColumnOrder {
    draft: Table,
    selected: usize,
}

impl ColumnOrder {
    pub(super) fn new(table: &Table) -> Self {
        Self {
            draft: table.clone(),
            selected: 0,
        }
    }

    pub(super) fn fields(&mut self, ui: &Ui) {
        ui.plain_text("Selected Columns");
        let list = ui.child_window("##table-columns").size(LIST).border(true);
        list.build(|| {
            for (index, name) in self.draft.column_labels().iter().enumerate() {
                let _id = ui.push_id_usize(index);
                let row = ui.choice_row_config(name);
                if row.selected(index == self.selected).build() {
                    self.selected = index;
                }
            }
        });
        ui.same_line();
        ui.group(|| self.moves(ui));
    }

    fn moves(&mut self, ui: &Ui) {
        if button(ui, "Move Up", self.selected > 0) && self.draft.move_column_up(self.selected) {
            self.selected -= 1;
        }
        let has_next = self.selected + 1 < self.draft.columns.len();
        if button(ui, "Move Down", has_next) && self.draft.move_column_down(self.selected) {
            self.selected += 1;
        }
    }

    pub(super) fn change(&mut self, table: &mut Table) {
        table.clone_from(&self.draft);
    }
}

pub(super) struct ColumnWidth {
    column: usize,
    width: String,
}

impl ColumnWidth {
    pub(super) fn new(column: usize, now: &Column) -> Self {
        let width = now.width_mm.to_string();
        Self { column, width }
    }

    pub(super) fn fields(&mut self, ui: &Ui) -> bool {
        text(ui, "Width (mm)", &mut self.width, true);
        above_zero(&self.width).is_some()
    }

    pub(super) fn change(&self, table: &mut Table) {
        let column = table.columns.get_mut(self.column);
        if let Some((column, width)) = column.zip(above_zero(&self.width)) {
            column.width_mm = width;
        }
    }
}

/// A length or a factor that a person typed.
pub(super) fn above_zero(text: &str) -> Option<f64> {
    let value = text.trim().parse::<f64>().ok();
    value.filter(|value| value.is_finite() && *value > 0.)
}
