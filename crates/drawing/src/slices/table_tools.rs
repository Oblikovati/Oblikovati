// SPDX-License-Identifier: GPL-2.0-only
//! Where the general tables of a sheet are, and which files can be their source (#4399).

use super::{DrawingCommandSlice, sheet_drawing, wire::wire_err};
use crate::model::{DrawingDocument, DrawingGeneralTableDefinition, TableFirstRow};
use oblikovati_foundation::DomainError;
use std::path::Path;

impl DrawingCommandSlice {
    /// The name of the table at a point of the active sheet, or `None` where the sheet has no
    /// table.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let drawing = DrawingDocument::new();
    /// let table = DrawingCommandSlice::table_at(&drawing, [10.0, 10.0]);
    /// assert!(table.is_none(), "a new sheet has no table");
    /// ```
    pub fn table_at(doc: &DrawingDocument, point_mm: [f64; 2]) -> Option<&str> {
        let tables = doc.general_tables_on_sheet(doc.active_sheet());
        let table = sheet_drawing::table_at(&tables, point_mm)?;
        Some(&table.name)
    }

    /// The lower left and the upper right corner of a table of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let bounds = DrawingCommandSlice::table_bounds(&DrawingDocument::new(), "TABLE");
    /// assert!(bounds.is_none(), "a new sheet has no table");
    /// ```
    pub fn table_bounds(doc: &DrawingDocument, name: &str) -> Option<[[f64; 2]; 2]> {
        sheet_drawing::table_bounds(doc.general_table(doc.active_sheet(), name)?)
    }

    /// Refuse a file that has no rows for a table.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::DrawingCommandSlice;
    /// DrawingCommandSlice::check_table_source("cuts.csv", "Item,Length\nRail,40").unwrap();
    /// assert!(DrawingCommandSlice::check_table_source("block.opd", "{}").is_err());
    /// ```
    pub fn check_table_source(path: &str, content: &str) -> Result<(), DomainError> {
        let ending = Path::new(path).extension().unwrap_or_default();
        if !ending.eq_ignore_ascii_case("csv") {
            let expected = "a CSV file with the ending \"csv\"";
            let refusal = format!("{expected}, got {path:?}");
            return Err(wire_err("table source", refusal));
        }
        let table = DrawingGeneralTableDefinition::from_csv(
            "",
            [0.0; 2],
            path,
            content,
            TableFirstRow::Headings,
        );
        table
            .map(|_| ())
            .map_err(|cause| wire_err("table source", format!("{cause}, got {path:?}")))
    }
}

#[cfg(test)]
#[path = "table_tools_tests.rs"]
mod tests;
