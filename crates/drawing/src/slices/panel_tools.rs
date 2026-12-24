// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the items that are on a drawing now, with the values of the items.

use super::{DrawingCommandSlice, panel_commit, sheet_drawing};
use crate::model::DrawingDocument;
use oblikovati_command_core::InteractiveTool;
use oblikovati_foundation::DomainError;

impl DrawingCommandSlice {
    /// The panel of a dimension of the active sheet, with the values that the dimension has now.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let missing = DrawingCommandSlice::dimension_tool(&DrawingDocument::new(), "DIM1");
    /// assert!(missing.is_err());
    /// ```
    pub fn dimension_tool(
        doc: &DrawingDocument,
        name: &str,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::dimension_tool(doc, name)
    }

    /// The panel of a view of the drawing, with the values that the view has now. `ordinal` is the
    /// one-based position of the view, counted through all sheets.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// assert!(DrawingCommandSlice::view_tool(&DrawingDocument::new(), 1).is_err());
    /// ```
    pub fn view_tool(
        doc: &DrawingDocument,
        ordinal: u64,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::view_tool(doc, ordinal)
    }

    /// The panel of the table at a point of the active sheet, or `None` where the sheet has no
    /// table.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let tool = DrawingCommandSlice::table_tool_at(&DrawingDocument::new(), [10.0, 10.0]);
    /// assert!(tool.unwrap().is_none(), "a new sheet has no table");
    /// ```
    pub fn table_tool_at(
        doc: &DrawingDocument,
        point_mm: [f64; 2],
    ) -> Result<Option<Box<dyn InteractiveTool>>, DomainError> {
        let tables = doc.general_tables_on_sheet(doc.active_sheet());
        let found = sheet_drawing::table_at(&tables, point_mm);
        found
            .map(|index| panel_commit::table_tool(doc, index))
            .transpose()
    }

    /// The panel of a sheet, with the values that the sheet has now. `ordinal` is the one-based
    /// position of the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let tool = DrawingCommandSlice::sheet_tool(&DrawingDocument::new(), 1).unwrap();
    /// assert_eq!(tool.command_id(), "Drawing.AddSheet");
    /// ```
    pub fn sheet_tool(
        doc: &DrawingDocument,
        ordinal: u64,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::sheet_tool(doc, ordinal)
    }

    /// The panel that keeps the paper of a sheet as a named format. `ordinal` is the one-based
    /// position of the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let tool = DrawingCommandSlice::sheet_format_tool(&DrawingDocument::new(), 1).unwrap();
    /// assert!(!tool.panel_spec().is_valid(), "the format has no name yet");
    /// ```
    pub fn sheet_format_tool(
        doc: &DrawingDocument,
        ordinal: u64,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::format_tool(doc, ordinal)
    }
}
