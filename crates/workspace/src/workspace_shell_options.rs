// SPDX-License-Identifier: GPL-2.0-only
//! Application options that the window reads for each frame (#4308).

use crate::{WorkspaceError, workspace::Workspace};
use oblikovati_api::wire::{ObjectVisibilityView, PartOptionsView};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::{DocumentFiles, SavedPicture, preview_picture_of_file};
use std::path::Path;

impl<F: DocumentFiles> Workspace<F> {
    /// The Part options that `options.setGroup` changes.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.part_options().startup_sketch_plane.is_none());
    /// ```
    pub fn part_options(&self) -> &PartOptionsView {
        &self.state.shell.part_options
    }

    /// The size and the pixels of the picture in a file that is not open; `None` without one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.closed_file_picture("missing.opd".as_ref()).is_none());
    /// ```
    pub fn closed_file_picture(&self, path: &Path) -> Option<([u32; 2], Vec<[u8; 3]>)> {
        let picture = preview_picture_of_file(path)?;
        Some((picture.extent, picture.rgb))
    }

    /// Keep the picture that the next save of `id` writes; `None` removes the picture of the file.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let unknown = oblikovati_foundation::DocumentId::new(9).unwrap();
    /// assert!(ws.keep_document_picture(unknown, None).is_err());
    /// ```
    pub fn keep_document_picture(
        &mut self,
        id: DocumentId,
        picture: Option<([u32; 2], Vec<[u8; 3]>)>,
    ) -> Result<(), WorkspaceError> {
        self.state.require_document(id)?;
        let picture = picture.map(|(extent, rgb)| SavedPicture { extent, rgb });
        let kept = &mut self.state.session_scalars.document_pictures;
        kept.insert(id, picture);
        Ok(())
    }

    /// The categories of objects that `ui.setObjectVisibility` shows or hides.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.object_visibility().sketches);
    /// ```
    pub fn object_visibility(&self) -> &ObjectVisibilityView {
        &self.state.shell.object_visibility
    }
}
