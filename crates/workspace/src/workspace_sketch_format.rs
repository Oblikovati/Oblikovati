// SPDX-License-Identifier: GPL-2.0-only

//! The center point format of the selected sketch points (#4422).

use crate::{types::WorkspaceError, workspace::Workspace, workspace_sketch_commit::sketch_error};
use oblikovati_sketch::SketchEntityId;
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// Turn the selected points of the open sketch into center points as one undo step. When all
    /// of them are center points, turn them back. Returns whether they are center points now.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.toggle_selected_center_points().is_err());
    /// ```
    pub fn toggle_selected_center_points(&mut self) -> Result<bool, WorkspaceError> {
        let selected = self.selected_sketch_entities().into_iter();
        let entities: Vec<_> = selected.map(SketchEntityId).collect();
        let (document, sketch) = self.open_sketch().ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "center point: expected an open sketch, got none for {entities:?}"
            ))
        })?;
        self.state
            .edit_sketch_owner(document, "Center Point", |part| {
                part.edit_sketches(|sketches, _, _| {
                    let changed = sketches.toggle_center_points(sketch, &entities);
                    changed.map_err(sketch_error)
                })
            })
    }
}
