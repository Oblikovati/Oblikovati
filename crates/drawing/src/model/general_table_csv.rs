// SPDX-License-Identifier: GPL-2.0-only
//! CSV ingestion and update reconciliation for drawing general tables.
use super::DrawingError;
use super::general_table::{
    DrawingGeneralTableDefinition, TableColumnDefinition, TableColumnUnitFormat, TableDataSource,
    TableJustification, TableRowDefinition,
};

/// Parse simple comma-separated rows, trimming cell whitespace and ignoring empty trailing lines.
pub fn parse_csv_rows(content: &str) -> Vec<Vec<String>> {
    content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.split(',')
                .map(|cell| cell.trim().to_owned())
                .collect::<Vec<_>>()
        })
        .collect()
}

impl DrawingGeneralTableDefinition {
    /// Construct a CSV-backed general table from file path and content.
    pub fn from_csv(
        name: impl Into<String>,
        origin_mm: [f64; 2],
        path: impl Into<String>,
        content: &str,
        use_first_row_as_headers: bool,
    ) -> Result<Self, DrawingError> {
        let parsed = parse_csv_rows(content);
        let Some(first_row) = parsed.first() else {
            return Err(DrawingError("CSV table source: file is empty".into()));
        };
        let col_count = parsed.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let columns: Vec<TableColumnDefinition> = (0..col_count)
            .map(|idx| TableColumnDefinition {
                id: idx,
                heading: if use_first_row_as_headers {
                    first_row.get(idx).cloned().unwrap_or_default()
                } else {
                    String::new()
                },
                width_mm: 28.0,
                heading_justification: TableJustification::Center,
                value_justification: TableJustification::Left,
                use_default_formatting: true,
                unit_format: TableColumnUnitFormat::default(),
            })
            .collect();
        let data_rows: Vec<Vec<String>> = parsed
            .into_iter()
            .skip(1)
            .map(|mut row| {
                row.resize(col_count, String::new());
                row
            })
            .collect();
        let rows: Vec<TableRowDefinition> = data_rows
            .iter()
            .enumerate()
            .map(|(source_idx, cells)| TableRowDefinition {
                cells: cells.clone(),
                visible: true,
                wrap_at_row: false,
                source_derived: true,
                source_key: Some(source_idx),
                static_value: false,
            })
            .collect();
        let mut table = Self::empty(name, origin_mm, col_count, 0);
        table.columns = columns;
        table.rows = rows;
        table.source = TableDataSource::Csv {
            path: path.into(),
            use_first_row_as_headers,
            last_snapshot: data_rows,
        };
        Ok(table)
    }

    /// Return whether the external CSV file on disk differs from the stored snapshot.
    pub fn is_csv_out_of_date(&self) -> bool {
        let TableDataSource::Csv {
            path,
            last_snapshot,
            ..
        } = &self.source
        else {
            return false;
        };
        let Ok(content) = std::fs::read_to_string(path) else {
            return false;
        };
        let parsed = parse_csv_rows(&content);
        let col_count = self.columns.len().max(1);
        let current_data: Vec<Vec<String>> = parsed
            .into_iter()
            .skip(1)
            .map(|mut row| {
                row.resize(col_count, String::new());
                row
            })
            .collect();
        current_data != *last_snapshot
    }

    /// Reconcile CSV updates while preserving row ordering (e.g. sorting) and locally inserted rows.
    pub fn apply_csv_update(&mut self, content: &str) -> bool {
        let TableDataSource::Csv { last_snapshot, .. } = &mut self.source else {
            return false;
        };
        let parsed = parse_csv_rows(content);
        if parsed.is_empty() {
            return false;
        }
        let col_count = self.columns.len().max(1);
        let new_data: Vec<Vec<String>> = parsed
            .into_iter()
            .skip(1)
            .map(|mut row| {
                row.resize(col_count, String::new());
                row
            })
            .collect();
        if new_data == *last_snapshot {
            return false;
        }
        let col_order: Vec<usize> = self.columns.iter().map(|c| c.id).collect();
        for row in &mut self.rows {
            if let Some(src_idx) = row.source_key
                && row.source_derived
                && !row.static_value
                && let Some(src_cells) = new_data.get(src_idx)
            {
                row.cells = col_order
                    .iter()
                    .map(|&cid| src_cells.get(cid).cloned().unwrap_or_default())
                    .collect();
            }
        }
        let existing_keys: std::collections::HashSet<usize> =
            self.rows.iter().filter_map(|r| r.source_key).collect();
        for (src_idx, src_cells) in new_data.iter().enumerate() {
            if !existing_keys.contains(&src_idx) {
                let cells = col_order
                    .iter()
                    .map(|&cid| src_cells.get(cid).cloned().unwrap_or_default())
                    .collect();
                self.rows.push(TableRowDefinition {
                    cells,
                    visible: true,
                    wrap_at_row: false,
                    source_derived: true,
                    source_key: Some(src_idx),
                    static_value: false,
                });
            }
        }
        *last_snapshot = new_data;
        true
    }
}

#[cfg(test)]
#[path = "general_table_csv_tests.rs"]
mod tests;
