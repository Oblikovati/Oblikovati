// SPDX-License-Identifier: GPL-2.0-only
//! Sort Table: up to three columns that give the order of the rows.

use super::Table;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::rows::radio;
use crate::declarative::view_models::drawing::GuiTableSortKey;
use imgui::Ui;

const CAPTIONS: [&str; 3] = ["Sort by", "Then by", "Then by"];
const NONE: &str = "none";

pub(super) struct Sorting {
    names: Vec<String>,
    /// The column of each key, and true for a descending order.
    keys: [(Option<usize>, bool); 3],
}

impl Sorting {
    pub(super) fn new(table: &Table) -> Self {
        Self {
            names: table.column_labels(),
            keys: [(None, false); 3],
        }
    }

    pub(super) fn fields(&mut self, ui: &Ui) {
        for index in 0..self.keys.len() {
            let _id = ui.push_id_usize(index);
            let enabled = index == 0 || self.keys[index - 1].0.is_some();
            self.column(ui, index, enabled);
            let (column, descending) = &mut self.keys[index];
            let is_used = column.is_some();
            if radio(ui, "Ascending", !*descending, is_used) {
                *descending = false;
            }
            ui.same_line();
            if radio(ui, "Descending", *descending, is_used) {
                *descending = true;
            }
        }
    }

    fn column(&mut self, ui: &Ui, index: usize, enabled: bool) {
        let columns = self.free_columns(index);
        let own = self.keys[index].0;
        let mut chosen = columns.iter().position(|it| *it == own).unwrap_or_default();
        let name = |column: &Option<usize>| column.map_or(NONE, |at| &self.names[at]);
        let rows: Vec<_> = columns.iter().map(name).collect();
        let _disabled = ui.begin_disabled(!enabled);
        ui.set_next_item_width(300.);
        // The caption is the label of the list, thus the disabled list has no enabled caption.
        let list = ui.drop_list(CAPTIONS[index], rows[chosen]).enabled(enabled);
        if list.choose(&mut chosen, &rows) {
            self.choose(index, columns[chosen]);
        }
    }

    /// "none", and the columns that no key above this one has.
    fn free_columns(&self, index: usize) -> Vec<Option<usize>> {
        let above = &self.keys[..index];
        let is_free = |column: &usize| above.iter().all(|(own, _)| *own != Some(*column));
        let columns = (0..self.names.len()).filter(is_free).map(Some);
        [None].into_iter().chain(columns).collect()
    }

    /// A key below that has the same column, or that has no key above it, starts again.
    fn choose(&mut self, index: usize, column: Option<usize>) {
        self.keys[index] = (column, false);
        for below in index + 1..self.keys.len() {
            let is_orphan = self.keys[below - 1].0.is_none();
            if is_orphan || self.keys[below].0 == column {
                self.keys[below] = (None, false);
            }
        }
    }

    pub(super) fn change(&self, table: &mut Table) {
        let used = self.keys.iter().filter_map(|(column, descending)| {
            Some(GuiTableSortKey {
                column_index: (*column)?,
                ascending: !descending,
            })
        });
        table.sort_rows(&used.collect::<Vec<_>>());
    }
}
