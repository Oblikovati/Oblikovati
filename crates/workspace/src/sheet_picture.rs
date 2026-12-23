// SPDX-License-Identifier: GPL-2.0-only
//! The active sheet of any open drawing, for hosts that show it (#4421).

use crate::{
    DocumentFiles, OpenDocument, Workspace, WorkspaceError, host::resolve_drawing_source_part,
};
use oblikovati_drawing::SheetPicture;
use oblikovati_foundation::DocumentId;

impl<F: DocumentFiles> Workspace<F> {
    /// Lay out the active sheet of the drawing `id`, which can be behind another document.
    ///
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(workspace.drawing_sheet_picture(missing).is_err());
    /// ```
    pub fn drawing_sheet_picture(
        &mut self,
        id: DocumentId,
    ) -> Result<SheetPicture, WorkspaceError> {
        let part = resolve_drawing_source_part(&mut self.state, id)
            .map_err(|cause| WorkspaceError::Domain(cause.to_string()))?;
        let document = self.document(id).and_then(OpenDocument::as_drawing);
        let drawing = document.ok_or_else(|| {
            WorkspaceError::Invalid(format!("document {}: expected an open Drawing", id.raw()))
        })?;
        let picture = SheetPicture::of_active_sheet(drawing.document(), part.as_deref())?;
        Ok(picture)
    }

    /// Changes when the drawing `id` or the model that it shows changes.
    ///
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert_eq!(workspace.drawing_sheet_revision(missing), None);
    /// ```
    pub fn drawing_sheet_revision(&self, id: DocumentId) -> Option<[Option<u64>; 2]> {
        self.document(id).and_then(OpenDocument::as_drawing)?;
        let generation = |id| self.document(id).map(OpenDocument::generation);
        let model = self.state.dependencies().primary_source_of(id);
        Some([generation(id), model.and_then(generation)])
    }
}
