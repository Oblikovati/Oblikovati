// SPDX-License-Identifier: GPL-2.0-only
//! CSV ingestion and update reconciliation for drawing general tables.
use super::DrawingError;
use super::general_table::{
    DrawingGeneralTableDefinition, TableColumnDefinition, TableColumnUnitFormat, TableDataSource,
    TableJustification, TableRowDefinition,
};
use std::collections::HashMap;

/// The rows of a CSV file, without the spaces around a cell and without empty lines. A cell in
/// quotes can contain commas, line breaks, and doubled quotes (RFC 4180).
pub fn parse_csv_rows(content: &str) -> Vec<Vec<String>> {
    let mut reader = CsvReader::default();
    let mut rest = content.chars().peekable();
    while let Some(letter) = rest.next() {
        match (letter, reader.is_quoted) {
            // Two quotes in a quoted cell are one quote of its text.
            ('"', true) if rest.next_if_eq(&'"').is_some() => reader.cell.push('"'),
            ('"', true) => reader.is_quoted = false,
            ('"', false) if reader.cell.trim().is_empty() => reader.start_quotes(),
            (',', false) => reader.end_cell(),
            ('\n', false) => reader.end_row(),
            _ => reader.cell.push(letter),
        }
    }
    reader.end_row();
    reader.rows
}

#[derive(Default)]
struct CsvReader {
    rows: Vec<Vec<String>>,
    row: Vec<String>,
    cell: String,
    is_quoted: bool,
}

impl CsvReader {
    fn start_quotes(&mut self) {
        self.cell.clear();
        self.is_quoted = true;
    }

    fn end_cell(&mut self) {
        let cell = std::mem::take(&mut self.cell);
        self.row.push(cell.trim().to_owned());
    }

    fn end_row(&mut self) {
        self.end_cell();
        let row = std::mem::take(&mut self.row);
        if row.len() > 1 || !row[0].is_empty() {
            self.rows.push(row);
        }
    }
}

/// The rows below the headings, each with one cell for each column.
fn data_rows(rows: Vec<Vec<String>>, columns: usize) -> Vec<Vec<String>> {
    let filled = rows.into_iter().skip(1).map(|mut row| {
        row.resize(columns, String::new());
        row
    });
    filled.collect()
}

fn source_row(key: usize, cells: Vec<String>) -> TableRowDefinition {
    TableRowDefinition {
        cells,
        visible: true,
        wrap_at_row: false,
        source_derived: true,
        source_key: Some(key),
        static_value: false,
    }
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
        let data = data_rows(parsed, col_count);
        let mut table = Self::empty(name, origin_mm, col_count, 0);
        table.columns = columns;
        let rows = data.iter().cloned().enumerate();
        table.rows = rows.map(|(key, cells)| source_row(key, cells)).collect();
        table.source = TableDataSource::Csv {
            path: path.into(),
            use_first_row_as_headers,
            last_snapshot: data,
        };
        Ok(table)
    }

    /// True when the source file has other rows than at the last update.
    pub fn differs_from_csv(&self, content: &str) -> bool {
        let TableDataSource::Csv { last_snapshot, .. } = &self.source else {
            return false;
        };
        let rows = parse_csv_rows(content);
        !rows.is_empty() && data_rows(rows, self.columns.len()) != *last_snapshot
    }

    /// Take the rows of the source file. The order of the rows, the rows of the user, and the
    /// static rows stay; a row that is not in the file now goes away.
    pub fn apply_csv_update(&mut self, content: &str) -> bool {
        if !self.differs_from_csv(content) {
            return false;
        }
        let data = data_rows(parse_csv_rows(content), self.columns.len());
        let is_there = |row: &TableRowDefinition| {
            row.static_value || row.source_key.is_none_or(|key| key < data.len())
        };
        self.rows.retain(is_there);
        let places = self.rows.iter().enumerate();
        let places = places.filter_map(|(place, row)| Some((row.source_key?, place)));
        let places: HashMap<usize, usize> = places.collect();
        for (key, cells) in data.iter().enumerate() {
            self.follow_source(key, places.get(&key), cells);
        }
        if let TableDataSource::Csv { last_snapshot, .. } = &mut self.source {
            *last_snapshot = data;
        }
        true
    }

    /// Put the cells of the source in their row, or in a new row at the end.
    fn follow_source(&mut self, key: usize, place: Option<&usize>, source: &[String]) {
        let cell = |column: &TableColumnDefinition| source.get(column.id).cloned();
        let cells = self.columns.iter().map(|it| cell(it).unwrap_or_default());
        let cells = cells.collect();
        match place.and_then(|place| self.rows.get_mut(*place)) {
            Some(row) if row.static_value => {}
            Some(row) => row.cells = cells,
            None => self.rows.push(source_row(key, cells)),
        }
    }
}

#[cfg(test)]
#[path = "general_table_csv_tests.rs"]
mod tests;
