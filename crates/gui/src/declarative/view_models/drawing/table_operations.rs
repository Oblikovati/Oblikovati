// SPDX-License-Identifier: GPL-2.0-only
//! What the Table Editor does with the rows and the columns of a table (#4399).

use super::{
    GuiDrawingGeneralTableDefinition, GuiTableDataSource, GuiTableRowDefinition, GuiTableSortKey,
};
use std::cmp::Ordering;

impl GuiDrawingGeneralTableDefinition {
    /// A name for each column that no other column has. An empty heading gets a number.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition;
    /// let mut table = GuiDrawingGeneralTableDefinition::empty("TABLE", [80., 220.], 2, 3);
    /// table.columns[1].heading = "Column 1".into();
    /// assert_eq!(table.column_labels(), ["Column 1", "Column 1 (2)"]);
    /// ```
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
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition;
    /// let mut table = GuiDrawingGeneralTableDefinition::empty("TABLE", [80., 220.], 2, 3);
    /// table.set_cell(0, 1, "M8");
    /// assert_eq!(table.rows[0].cells[1], "M8");
    /// ```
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
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition;
    /// let mut table = GuiDrawingGeneralTableDefinition::empty("TABLE", [80., 220.], 2, 3);
    /// table.rows[0].source_derived = true;
    /// table.set_static(0, true);
    /// assert!(table.rows[0].static_value);
    /// ```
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

    /// Put a column one place nearer to the start, with its cells. False when it is the first one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition;
    /// let mut table = GuiDrawingGeneralTableDefinition::empty("TABLE", [80., 220.], 2, 3);
    /// assert!(table.move_column_up(1));
    /// assert_eq!(table.columns[0].heading, "Column 2");
    /// ```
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

    /// Put a column one place nearer to the end, with its cells. False when it is the last one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition;
    /// let mut table = GuiDrawingGeneralTableDefinition::empty("TABLE", [80., 220.], 2, 3);
    /// assert!(table.move_column_down(0));
    /// assert!(!table.move_column_down(1));
    /// ```
    pub fn move_column_down(&mut self, index: usize) -> bool {
        index + 1 < self.columns.len() && self.move_column_up(index + 1)
    }

    /// Add an empty row that no source changes.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition;
    /// let mut table = GuiDrawingGeneralTableDefinition::empty("TABLE", [80., 220.], 2, 3);
    /// table.insert_row_after(0);
    /// assert_eq!(table.rows.len(), 4);
    /// ```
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

    /// Remove a row of the user. A row of the source stays, and the result is false.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition;
    /// let mut table = GuiDrawingGeneralTableDefinition::empty("TABLE", [80., 220.], 2, 3);
    /// assert!(table.remove_row(0));
    /// table.rows[0].source_derived = true;
    /// assert!(!table.remove_row(0));
    /// ```
    pub fn remove_row(&mut self, index: usize) -> bool {
        let can_remove = self.rows.get(index).is_some_and(|r| !r.source_derived);
        if can_remove {
            self.rows.remove(index);
        }
        can_remove
    }

    /// Sort by the first key; the next keys decide between equal cells.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::view_models::drawing::GuiTableSortKey;
    /// use oblikovati_gui::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition;
    /// let mut table = GuiDrawingGeneralTableDefinition::empty("TABLE", [80., 220.], 2, 3);
    /// table.set_cell(0, 0, "10");
    /// table.set_cell(1, 0, "9");
    /// table.sort_rows(&[GuiTableSortKey { column_index: 0, ascending: true }]);
    /// assert_eq!(table.rows[0].cells[0], "9");
    /// ```
    pub fn sort_rows(&mut self, keys: &[GuiTableSortKey]) {
        self.rows.sort_by(|lhs, rhs| {
            let orders = keys.iter().map(|key| {
                let order = compare_cells(lhs.cell(key.column_index), rhs.cell(key.column_index));
                if key.ascending {
                    order
                } else {
                    order.reverse()
                }
            });
            let mut decided = orders.filter(|order| order.is_ne());
            decided.next().unwrap_or(Ordering::Equal)
        });
    }

    /// Turn the table; the angle stays from 0 to 359 degrees.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition;
    /// let mut table = GuiDrawingGeneralTableDefinition::empty("TABLE", [80., 220.], 2, 3);
    /// table.rotate_by(-90);
    /// assert_eq!(table.rotation_deg, 270);
    /// ```
    pub fn rotate_by(&mut self, delta_deg: i32) {
        self.rotation_deg = (self.rotation_deg + delta_deg).rem_euclid(360);
    }
}

impl GuiTableRowDefinition {
    /// The text of a cell; a cell that the row does not have is empty.
    fn cell(&self, column: usize) -> &str {
        self.cells.get(column).map_or("", String::as_str)
    }
}

/// Numbers come before texts: without one order for all cells the sort can panic.
fn compare_cells(lhs: &str, rhs: &str) -> Ordering {
    match (lhs.parse::<f64>(), rhs.parse::<f64>()) {
        (Ok(lhs), Ok(rhs)) => lhs.total_cmp(&rhs),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        (Err(_), Err(_)) => lhs.cmp(rhs),
    }
}
