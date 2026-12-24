// SPDX-License-Identifier: GPL-2.0-only
//! The changes of the views of the drawing in front: open, delete, and show them (#4434).

use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_drawing::DrawingCommandSlice;

impl<F: DocumentFiles> Workspace<F> {
    /// Open the panel of a change of a view, for example of the break "Break1".
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.edit_sheet_item_in_repl("Front", "Break1").is_err(), "no drawing is open");
    /// ```
    pub fn edit_sheet_item_in_repl(
        &mut self,
        view: &str,
        item: &str,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        self.open_drawing_tool(|drawing| DrawingCommandSlice::item_tool(drawing, view, item))
    }

    /// Delete a change of a view as one step of the undo.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.delete_sheet_item("Front", "Break1").is_err(), "no drawing is open");
    /// ```
    pub fn delete_sheet_item(&mut self, view: &str, item: &str) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front(&format!("Delete {item}"), |drawing| {
            DrawingCommandSlice::delete_item(drawing, view, item)
        })
    }

    /// Show or hide the lines of the crop of a view.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.show_crop_lines("Front", true).is_err(), "no drawing is open");
    /// ```
    pub fn show_crop_lines(&mut self, view: &str, show: bool) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("Display Crop Cut Lines", |drawing| {
            DrawingCommandSlice::show_crop_lines(drawing, view, show)
        })
    }

    /// The lines of the open Break panel across a view with these corners, for the pointer at `at`.
    /// Without this panel there are none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.break_guide([[0.0; 2], [80.0, 40.0]], [20.0, 10.0]).is_empty());
    /// ```
    pub fn break_guide(&self, corners: [[f64; 2]; 2], at: [f64; 2]) -> Vec<Vec<[f64; 2]>> {
        let tool = self.repl().active_tool();
        let tool = tool.filter(|tool| tool.command_id() == "Drawing.BreakView");
        // A panel with a wrong number shows the fault itself, and then the sheet has no lines.
        let lines = tool.map(|tool| DrawingCommandSlice::break_guide(tool, corners, at));
        lines.and_then(Result::ok).unwrap_or_default()
    }
}
