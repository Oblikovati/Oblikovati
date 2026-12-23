// SPDX-License-Identifier: GPL-2.0-only
//! Application options that the window reads for each frame (#4308).

use crate::workspace::Workspace;
use oblikovati_api::wire::{ObjectVisibilityView, PartOptionsView};
use oblikovati_storage::DocumentFiles;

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
