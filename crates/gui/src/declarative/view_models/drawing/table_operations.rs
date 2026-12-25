// SPDX-License-Identifier: GPL-2.0-only
//! What the Table Editor does with the rows and the columns of a table (#4399).

use super::{
    GuiDrawingGeneralTableDefinition, GuiTableDataSource, GuiTableRowDefinition, GuiTableSortKey,
};
use std::cmp::Ordering;

impl GuiDrawingGeneralTableDefinition {
    /// A name for each column that no other column has. An empty heading gets a number.
    pub fn column_labels(&self) -> Vec<String> {
        let mut labels: Vec<String> = Vec::new();
        for (index, column) in self.columns.iter().enumerate() {
            let number = index + 1;
            let mut label = match column.heading.trim() {
                "" => format!("Column {number}"),
                heading => heading.to_owned(),
            };
            while labels.contains(&label) {
                label.push_str(&format!(" ({number})"));
            }
            labels.push(label);
        }
        labels
    }

    /// Put the text of the user in a cell. The next update from the source keeps it.
    pub fn set_cell(&mut self, row: usize, column: usize, text: &str) {
        let count = self.columns.len();
        let Some(row) = self.rows.get_mut(row).filter(|_| column < count) else {
            return;
        };
        row.cells.resize(count, String::new());
        row.cells[column] = text.to_owned();
        row.static_value |= row.source_derived;
    }

    /// A static row keeps its cells. A row that is no longer static takes the cells of its source.
    pub fn set_static(&mut self, row: usize, is_static: bool) {
        let Some(row) = self.rows.get_mut(row).filter(|row| row.source_derived) else {
            return;
        };
        row.static_value = is_static;
        let GuiTableDataSource::Csv { last_snapshot, .. } = &self.source else {
            return;
        };
        let source = row.source_key.and_then(|key| last_snapshot.get(key));
        if let Some(source) = source.filter(|_| !is_static) {
            let cell = |id: usize| source.get(id).cloned().unwrap_or_default();
            row.cells = self.columns.iter().map(|column| cell(column.id)).collect();
        }
    }

    pub fn move_column_up(&mut self, index: usize) -> bool {
        if index == 0 || index >= self.columns.len() {
            return false;
        }
        self.columns.swap(index - 1, index);
        for row in &mut self.rows {
            if row.cells.len() < self.columns.len() {
                row.cells.resize(self.columns.len(), String::new());
            }
            row.cells.swap(index - 1, index);
        }
        true
    }

    pub fn move_column_down(&mut self, index: usize) -> bool {
        index + 1 < self.columns.len() && self.move_column_up(index + 1)
    }

    pub fn insert_row_after(&mut self, after_row_index: usize) {
        let pos = (after_row_index + 1).min(self.rows.len());
        self.rows.insert(
            pos,
            GuiTableRowDefinition {
                cells: vec![String::new(); self.columns.len()],
                visible: true,
                wrap_at_row: false,
                source_derived: false,
                source_key: None,
                static_value: false,
            },
        );
    }

    pub fn remove_row(&mut self, index: usize) -> bool {
        let can_remove = self.rows.get(index).is_some_and(|r| !r.source_derived);
        if can_remove {
            self.rows.remove(index);
        }
        can_remove
    }

    pub fn sort_rows(&mut self, keys: &[GuiTableSortKey]) {
        if keys.is_empty() {
            return;
        }
        self.rows.sort_by(|lhs, rhs| {
            for k in keys {
                let a = lhs
                    .cells
                    .get(k.column_index)
                    .map(String::as_str)
                    .unwrap_or("");
                let b = rhs
                    .cells
                    .get(k.column_index)
                    .map(String::as_str)
                    .unwrap_or("");
                // Numbers come before texts: without one order for all cells the sort can panic.
                let ord = match (a.parse::<f64>(), b.parse::<f64>()) {
                    (Ok(na), Ok(nb)) => na.total_cmp(&nb),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => a.cmp(b),
                };
                if ord != Ordering::Equal {
                    return if k.ascending { ord } else { ord.reverse() };
                }
            }
            Ordering::Equal
        });
    }

    pub fn rotate_by(&mut self, delta_deg: i32) {
        self.rotation_deg = (self.rotation_deg + delta_deg).rem_euclid(360);
    }
}
