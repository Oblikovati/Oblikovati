// SPDX-License-Identifier: GPL-2.0-only
//! The general tables of the active sheet: read, change, and update them from their files (#4399).
//! A table has the same JSON form here as in the drawing file, thus the caller needs no drawing
//! types.

use crate::{
    types::WorkspaceError, workspace::Workspace, workspace_drawing_commit::table_source,
    workspace_tool_commit::domain_err,
};
use oblikovati_api::wire::CommandLineResult;
use oblikovati_command_core::PanelValue;
use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
use oblikovati_foundation::{DocumentId, DomainError};
use oblikovati_storage::DocumentFiles;
use serde_json::Value;

impl<F: DocumentFiles> Workspace<F> {
    /// The tables of the active sheet, in the order of the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.sheet_tables().is_err(), "no drawing is open");
    /// ```
    pub fn sheet_tables(&self) -> Result<Vec<Value>, WorkspaceError> {
        let drawing = self.drawing_in_front()?;
        let tables = drawing.general_tables_on_sheet(drawing.active_sheet());
        let values = tables.into_iter().map(serde_json::to_value);
        let failed = |cause| WorkspaceError::Codec(format!("general table: {cause}"));
        values.collect::<Result<_, _>>().map_err(failed)
    }

    /// The name of the table at a point of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.sheet_table_at([10.0, 10.0]).is_none(), "no drawing is open");
    /// ```
    pub fn sheet_table_at(&self, point_mm: [f64; 2]) -> Option<String> {
        let table = DrawingCommandSlice::table_at(self.drawing_in_front().ok()?, point_mm)?;
        Some(table.to_owned())
    }

    /// The lower left and the upper right corner of a table of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.sheet_table_bounds("TABLE").is_none(), "no drawing is open");
    /// ```
    pub fn sheet_table_bounds(&self, name: &str) -> Option<[[f64; 2]; 2]> {
        DrawingCommandSlice::table_bounds(self.drawing_in_front().ok()?, name)
    }

    /// Put a changed table in the place of the table with the same name, as one undo step.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.change_sheet_table(serde_json::json!({})).is_err());
    /// ```
    pub fn change_sheet_table(&mut self, table: Value) -> Result<(), WorkspaceError> {
        self.edit_tables("Edit Table", |drawing| {
            let table = serde_json::from_value(table).map_err(|cause| fault(&cause))?;
            let sheet = drawing.active_sheet();
            let changed = drawing.update_general_table(sheet, table);
            changed.map_err(|cause| fault(&cause))
        })
    }

    /// If the source file of a table has other rows than the table. A file that the application
    /// cannot read gives no rows, thus the table then stays as it is.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!workspace.is_sheet_table_outdated("TABLE"), "no drawing is open");
    /// ```
    pub fn is_sheet_table_outdated(&mut self, name: &str) -> bool {
        let Ok((path, content)) = self.source_of_table(name) else {
            return false;
        };
        let Ok(drawing) = self.drawing_in_front() else {
            return false;
        };
        let tables = drawing.general_tables_on_sheet(drawing.active_sheet());
        let mut same = tables.iter().filter(|it| it.csv_path() == Some(&*path));
        same.any(|table| table.differs_from_csv(&content))
    }

    /// Take the rows of the source file of a table. All tables of the active sheet with the same
    /// file change in one undo step; the result is their number.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.update_sheet_table("TABLE").is_err(), "no drawing is open");
    /// ```
    pub fn update_sheet_table(&mut self, name: &str) -> Result<usize, WorkspaceError> {
        let (path, content) = self.source_of_table(name)?;
        self.edit_tables("Update Table", |drawing| {
            let sheet = drawing.active_sheet();
            let updated = drawing.update_general_tables_for_csv(sheet, &path, &content);
            updated.map_err(|cause| fault(&cause))
        })
    }

    /// Give a source file to the open panel of a new table. A file without rows for a table is
    /// refused, and the panel then keeps its source.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.give_source_to_table("cuts.csv").is_err(), "the file is not there");
    /// ```
    pub fn give_source_to_table(
        &mut self,
        path: &str,
    ) -> Result<CommandLineResult, WorkspaceError> {
        let content = table_source(self, path)?;
        DrawingCommandSlice::check_table_source(path, &content)?;
        Ok(self.edit_active_tool_field("source", PanelValue::Text(path.into())))
    }

    /// The path and the text of the source file of a table.
    fn source_of_table(&mut self, name: &str) -> Result<(String, String), WorkspaceError> {
        let drawing = self.drawing_in_front()?;
        let table = drawing.general_table(drawing.active_sheet(), name);
        let path = table.and_then(|table| table.csv_path());
        let missing = || format!("table {name:?}: expected a table with a source file");
        let path = path.ok_or_else(|| WorkspaceError::Invalid(missing()))?;
        let path = path.to_owned();
        let content = table_source(self, &path)?;
        Ok((path, content))
    }

    fn edit_tables<R>(
        &mut self,
        label: &str,
        change: impl FnOnce(&mut DrawingDocument) -> Result<R, DomainError>,
    ) -> Result<R, WorkspaceError> {
        self.drawing_in_front()?;
        let front = self.state.active_document_id();
        let missing = || WorkspaceError::NotFound("table: expected an open drawing".into());
        let id: DocumentId = front.ok_or_else(missing)?;
        Ok(self.state.edit_drawing(id, label, change)?.0)
    }
}

fn fault(cause: &dyn std::fmt::Display) -> DomainError {
    domain_err("drawing.table", cause.to_string())
}
