// SPDX-License-Identifier: GPL-2.0-only
//! The changes of the views of the drawing in front: open, delete, and show them (#4434).

use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_drawing::DrawingCommandSlice;
use oblikovati_foundation::SheetSketchShape;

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

    /// Start an empty sketch on a view. The result is the name of the sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.start_view_sketch("Front").is_err(), "no drawing is open");
    /// ```
    pub fn start_view_sketch(&mut self, view: &str) -> Result<String, WorkspaceError> {
        let mut name = String::new();
        self.change_sheet_in_front("Start Sketch", |drawing| {
            name = DrawingCommandSlice::start_sketch(drawing, view)?;
            Ok(())
        })?;
        Ok(name)
    }

    /// Add a shape to the sketch `(view, sketch)` as one step of the undo.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::SheetSketchShape;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let (place, points) = (("Front", "Sketch1"), [[0.0, 0.0], [5.0, 0.0]]);
    /// assert!(workspace.draw_in_view_sketch(place, SheetSketchShape::Line, points).is_err());
    /// ```
    pub fn draw_in_view_sketch(
        &mut self,
        place: (&str, &str),
        shape: SheetSketchShape,
        points: [[f64; 2]; 2],
    ) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front(&format!("Draw {shape:?}"), |drawing| {
            DrawingCommandSlice::draw_in_sketch(drawing, place, shape, points)
        })
    }

    /// Crop a view with the closed profile of one of its sketches.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.crop_with_view_sketch("Front", "Sketch1").is_err(), "no drawing is open");
    /// ```
    pub fn crop_with_view_sketch(
        &mut self,
        view: &str,
        sketch: &str,
    ) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("Crop", |drawing| {
            DrawingCommandSlice::crop_with_sketch(drawing, view, sketch)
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
