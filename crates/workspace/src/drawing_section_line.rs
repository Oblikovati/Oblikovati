// SPDX-License-Identifier: GPL-2.0-only
//! What the menu of a cutting line needs from the drawing in front (#4434).

use crate::{Workspace, WorkspaceError};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
use oblikovati_foundation::DomainError;
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// The section whose cutting line is near a point of the active sheet, and if the sheet shows
    /// the entire line.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.section_line_near([10.0, 10.0], 2.0).is_none());
    /// ```
    pub fn section_line_near(&self, at_mm: [f64; 2], reach_mm: f64) -> Option<(&str, bool)> {
        let drawing = self.drawing_in_front().ok()?;
        let view = drawing.section_with_line_at(at_mm, reach_mm)?;
        let section = view.section.as_ref()?;
        Some((&view.name, section.show_entire_line))
    }

    /// The detail whose fence is near a point of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.detail_fence_near([10.0, 10.0], 2.0).is_none());
    /// ```
    pub fn detail_fence_near(&self, at_mm: [f64; 2], reach_mm: f64) -> Option<&str> {
        let drawing = self.drawing_in_front().ok()?;
        let view = drawing.detail_with_fence_at(at_mm, reach_mm)?;
        Some(&view.name)
    }

    /// Open the window for the shapes and the lines of a detail of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.edit_detail_in_repl("A").is_err(), "no drawing is open");
    /// ```
    pub fn edit_detail_in_repl(&mut self, name: &str) -> Result<PropertyPanelSpec, WorkspaceError> {
        self.open_drawing_tool(|drawing| DrawingCommandSlice::detail_tool(drawing, name))
    }

    /// Let a section look to the other side of its cutting line.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.reverse_section("A").is_err(), "no drawing is open");
    /// ```
    pub fn reverse_section(&mut self, name: &str) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("Reverse Section", |drawing| {
            DrawingCommandSlice::reverse_section(drawing, name)
        })
    }

    /// Show the entire cutting line of a section, or only its ends.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.show_section_line("A", true).is_err(), "no drawing is open");
    /// ```
    pub fn show_section_line(&mut self, name: &str, entire: bool) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("Show Entire Line", |drawing| {
            DrawingCommandSlice::show_section_line(drawing, name, entire)
        })
    }

    /// Open the window for the depth of a section of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.edit_section_in_repl("A").is_err(), "no drawing is open");
    /// ```
    pub fn edit_section_in_repl(
        &mut self,
        name: &str,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        self.open_drawing_tool(|drawing| DrawingCommandSlice::section_tool(drawing, name))
    }

    /// Open the window for the first or for the last arrowhead of a cutting line.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.edit_arrowhead_in_repl("A", true).is_err(), "no drawing is open");
    /// ```
    pub fn edit_arrowhead_in_repl(
        &mut self,
        name: &str,
        is_first: bool,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        self.open_drawing_tool(|drawing| {
            DrawingCommandSlice::arrowhead_tool(drawing, name, is_first)
        })
    }

    /// The parent view, the name of the sketch, and the points on the sheet of a cutting line.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.section_line_sketch("A").is_err(), "no drawing is open");
    /// ```
    pub fn section_line_sketch(
        &self,
        section: &str,
    ) -> Result<(String, String, Vec<[f64; 2]>), WorkspaceError> {
        let drawing = self.drawing_in_front()?;
        Ok(DrawingCommandSlice::section_line_sketch(drawing, section)?)
    }

    /// Make a cutting line longer with a line that touches one of its ends.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0], [5.0, 0.0]];
    /// assert!(workspace.extend_section_line("A", line, 1.0).is_err(), "no drawing is open");
    /// ```
    pub fn extend_section_line(
        &mut self,
        section: &str,
        line: [[f64; 2]; 2],
        reach_mm: f64,
    ) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("Edit Section Line", |drawing| {
            DrawingCommandSlice::extend_section_line(drawing, section, line, reach_mm)
        })
    }

    /// Change the drawing in front as one step of the undo.
    pub(crate) fn change_sheet_in_front(
        &mut self,
        title: &str,
        edit: impl FnOnce(&mut DrawingDocument) -> Result<(), DomainError>,
    ) -> Result<(), WorkspaceError> {
        self.drawing_in_front()?;
        let missing = || WorkspaceError::NotFound(format!("{title}: no document"));
        let id = self.state.active_document_id().ok_or_else(missing)?;
        self.state.edit_drawing(id, title, edit)?;
        Ok(())
    }
}
