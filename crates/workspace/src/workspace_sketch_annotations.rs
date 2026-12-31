// SPDX-License-Identifier: GPL-2.0-only

//! Dimension labels and marks of the sketches in the active part (#4308).

use crate::{
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{edited_sketch, preview_dimension},
    workspace_sketch_selection::DIMENSION_TOOL,
    workspace_state::WorkspaceState,
};
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use oblikovati_foundation::{DocumentId, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::DocumentSketchId;
use oblikovati_storage::DocumentFiles;
use std::borrow::Cow;

impl WorkspaceState {
    /// The sketch that the user edits, when it is hidden. The user must see it during the edit, and
    /// it is hidden again after Finish Sketch, thus the document does not change (#4430).
    pub(crate) fn hidden_open_sketch(&self, id: DocumentId) -> Option<DocumentSketchId> {
        let opened = edited_sketch(self, id).ok()?;
        let sketch = self.sketches_of(id)?.get(opened).ok()?;
        (!sketch.visible()).then_some(opened)
    }
}

/// The part as the window shows it: `opened` is visible.
pub(crate) fn with_shown_sketch(
    part: &PartDocument,
    opened: Option<DocumentSketchId>,
) -> Result<Cow<'_, PartDocument>, DomainError> {
    let Some(opened) = opened else {
        return Ok(Cow::Borrowed(part));
    };
    let mut shown = part.clone();
    shown.edit_sketches(|sketches, _, _| {
        let set = sketches.set_visible(opened, true);
        set.map_err(|cause| DomainError::Validation {
            subject: "the sketch in edit".into(),
            expected: cause.to_string(),
        })
    })?;
    Ok(Cow::Owned(shown))
}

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
        let opened = self.state.hidden_open_sketch(id);
        self.state.read_sketch_owner(id, |evaluated, part| {
            let shown = with_shown_sketch(part, opened)?;
            Ok(evaluated.sketch_annotations(&shown))
        })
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

    /// Change the visibility of the relation marks (`Sketch.ShowConstraints`), of the freedom marks
    /// (`Sketch.ShowDegreesOfFreedom`), or of the formats of the curves (`Sketch.ShowFormat`), as
    /// one undo step. Returns the new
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
        let Some((label, toggle)) = mark_toggle(command) else {
            return Ok(None);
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

/// The name of the undo step of a command for the look of a sketch, and its change.
fn mark_toggle(command: &str) -> Option<(&'static str, MarkToggle)> {
    Some(match command {
        "Sketch.ShowConstraints" => (
            "Show Constraints",
            PartDocument::toggle_sketch_constraint_marks,
        ),
        "Sketch.ShowDegreesOfFreedom" => (
            "Show Degrees of Freedom",
            PartDocument::toggle_sketch_freedom_marks,
        ),
        "Sketch.ShowFormat" => ("Show Format", toggle_formats),
        _ => return None,
    })
}

/// The formats are visible or hidden in all sketches of the document.
fn toggle_formats(part: &mut PartDocument, _: DocumentSketchId) -> Result<bool, DomainError> {
    part.edit_sketches_and_parameters(|sketches, _, _, _| {
        let shown = !sketches.show_format();
        sketches.set_show_format(shown);
        Ok(shown)
    })
}

type MarkToggle = fn(&mut PartDocument, DocumentSketchId) -> Result<bool, DomainError>;
