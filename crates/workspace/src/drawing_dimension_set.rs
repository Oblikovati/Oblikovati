// SPDX-License-Identifier: GPL-2.0-only
//! Changes of the dimensions of the sheet in front: one dimension, or a baseline set (#4434).

use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_command_core::PanelValue;
use oblikovati_drawing::{BaselineLayout, DrawingCommandSlice};

impl<F: DocumentFiles> Workspace<F> {
    /// The layout and the origin that a new member of the set of a dimension continues; `None` for
    /// a dimension that is not in a set.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.baseline_layout("DIM1").is_none(), "no drawing is open");
    /// ```
    pub fn baseline_layout(&self, name: &str) -> Option<(BaselineLayout, [f64; 2])> {
        DrawingCommandSlice::baseline_layout(self.drawing_in_front().ok()?, name)
    }

    /// The lines of a dimension, or of all members of its set, in millimetres of the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.dimension_outlines("DIM1").is_empty(), "no drawing is open");
    /// ```
    pub fn dimension_outlines(&self, name: &str) -> Vec<Vec<[f64; 2]>> {
        let drawing = self.drawing_in_front().ok();
        drawing.map_or_else(Vec::new, |drawing| {
            DrawingCommandSlice::dimension_outlines(drawing, name)
        })
    }

    /// Measure all members of a set from the far end of one member.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.make_baseline_origin("DIM1").is_err(), "no drawing is open");
    /// ```
    pub fn make_baseline_origin(&mut self, name: &str) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("Make Origin", |drawing| {
            DrawingCommandSlice::make_baseline_origin(drawing, name)
        })
    }

    /// Put the lines of a set in equal steps.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.arrange_baseline_set("DIM1").is_err(), "no drawing is open");
    /// ```
    pub fn arrange_baseline_set(&mut self, name: &str) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("Arrange Dimensions", |drawing| {
            DrawingCommandSlice::arrange_baseline_set(drawing, name)
        })
    }

    /// Take a dimension out of its set.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.detach_baseline_member("DIM1").is_err(), "no drawing is open");
    /// ```
    pub fn detach_baseline_member(&mut self, name: &str) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("Detach Member", |drawing| {
            DrawingCommandSlice::detach_baseline_member(drawing, name)
        })
    }

    /// Move the line and the text of a dimension to a point of the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.move_dimension("DIM1", [0.0; 2]).is_err(), "no drawing is open");
    /// ```
    pub fn move_dimension(&mut self, name: &str, text_mm: [f64; 2]) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("Move Dimension", |drawing| {
            DrawingCommandSlice::move_dimension(drawing, name, text_mm)
        })
    }

    /// The name of the view that a dimension measures.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.view_of_dimension("DIM1").is_none(), "no drawing is open");
    /// ```
    pub fn view_of_dimension(&self, name: &str) -> Option<&str> {
        let drawing = self.drawing_in_front().ok()?;
        let mut own = drawing
            .dimensions_on_sheet(drawing.active_sheet())
            .into_iter();
        let own = own.find(|dimension| dimension.name == name)?;
        Some(own.view_name.as_str())
    }

    /// Attach a dimension to the same model edges in another view of the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.move_dimension_to_view("DIM1", "VIEW2").is_err(), "no drawing is open");
    /// ```
    pub fn move_dimension_to_view(&mut self, name: &str, view: &str) -> Result<(), WorkspaceError> {
        let (_, open) = self.drawing_with_models()?;
        self.change_sheet_in_front("Move Dimension", |drawing| {
            DrawingCommandSlice::move_dimension_to_view(drawing, &open.models(), name, view)
        })
    }

    /// Give fields of the dimension editor to all members of a set.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.show_baseline_set("DIM1", &[]).is_err(), "no drawing is open");
    /// ```
    pub fn show_baseline_set(
        &mut self,
        name: &str,
        fields: &[(&str, PanelValue)],
    ) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("Edit Dimension Set", |drawing| {
            DrawingCommandSlice::show_baseline_set(drawing, name, fields)
        })
    }
}
