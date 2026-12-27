// SPDX-License-Identifier: GPL-2.0-only

//! Dimension labels and marks of the sketches in the active part (#4308).

use crate::{
    types::WorkspaceError, workspace::Workspace, workspace_sketch_commit::preview_dimension,
    workspace_sketch_selection::DIMENSION_TOOL,
};
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use oblikovati_foundation::DomainError;
use oblikovati_part::PartDocument;
use oblikovati_sketch::DocumentSketchId;
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// The labels and marks that a window writes near the sketches of the active part. A document
    /// without 2D or 3D sketches has none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_annotations().unwrap().is_empty());
    /// ```
    pub fn sketch_annotations(&mut self) -> Result<Vec<SketchAnnotation>, WorkspaceError> {
        let Some(id) = self.active_document_id() else {
            return Ok(Vec::new());
        };
        let sketches = self.state.sketches_of(id);
        if sketches.is_none_or(|sketches| {
            sketches.sketches().is_empty() && sketches.spatial_sketches().is_empty()
        }) {
            return Ok(Vec::new());
        }
        self.state
            .read_sketch_owner(id, |evaluated, part| Ok(evaluated.sketch_annotations(part)))
    }

    /// The label that the running Dimension tool shows at `place` before the click there. The
    /// positions are on the plane of the open sketch, in centimeters. `None` when the selected
    /// entities do not make a dimension yet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.dimension_preview([0.0, 0.0]).is_none());
    /// ```
    pub fn dimension_preview(&self, place: [f64; 2]) -> Option<SketchDimensionLabel> {
        let tool = self.state.repl.active_tool()?;
        let tool = (tool.command_id() == DIMENSION_TOOL).then_some(tool)?;
        let (document, sketch) = self.open_sketch()?;
        let part = self.state.require_part(document).ok()?.document();
        preview_dimension(part, sketch, (tool.commit_values(), place)).ok()
    }

    /// Change the visibility of the relation marks (`Sketch.ShowConstraints`) or of the freedom
    /// marks (`Sketch.ShowDegreesOfFreedom`) of the open sketch, as one undo step. Returns the new
    /// state, and `None` for each other command.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.toggle_sketch_marks("Sketch.Line").unwrap().is_none());
    /// assert!(ws.toggle_sketch_marks("Sketch.ShowConstraints").is_err());
    /// ```
    pub fn toggle_sketch_marks(&mut self, command: &str) -> Result<Option<bool>, WorkspaceError> {
        let (label, toggle): (_, MarkToggle) = match command {
            "Sketch.ShowConstraints" => (
                "Show Constraints",
                PartDocument::toggle_sketch_constraint_marks,
            ),
            "Sketch.ShowDegreesOfFreedom" => (
                "Show Degrees of Freedom",
                PartDocument::toggle_sketch_freedom_marks,
            ),
            _ => return Ok(None),
        };
        let (document, sketch) = self.open_sketch().ok_or_else(|| {
            WorkspaceError::Invalid(format!("{command}: expected an open sketch, got none"))
        })?;
        let edit = self
            .state
            .edit_sketch_owner(document, label, |part| toggle(part, sketch));
        edit.map(Some)
    }

    /// Whether the open sketch shows its relation marks and its freedom marks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.sketch_marks_shown(), [false; 2]);
    /// ```
    pub fn sketch_marks_shown(&self) -> [bool; 2] {
        let open = self.open_sketch();
        let shown = open.and_then(|(document, sketch)| {
            let placed = self.state.sketches_of(document)?.get(sketch).ok()?;
            Some([
                placed.constraints_shown(),
                placed.degrees_of_freedom_shown(),
            ])
        });
        shown.unwrap_or_default()
    }
}

type MarkToggle = fn(&mut PartDocument, DocumentSketchId) -> Result<bool, DomainError>;
