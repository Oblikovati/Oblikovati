// SPDX-License-Identifier: GPL-2.0-only
//! Link the parameters of a document that is not open: the file opens without a tab (#4430).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_foundation::{DocumentId, GuidSource};
use oblikovati_storage::DocumentFiles;
use std::path::Path;

impl<F: DocumentFiles> Workspace<F> {
    /// Open a file that gives parameters to the active document, which stays in front. A file
    /// without a numeric user parameter is refused and is not open after that.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let mut guids = oblikovati_foundation::SystemGuidSource;
    /// let file = std::path::Path::new("/sizes.opd");
    /// assert!(workspace.open_link_source(file, "1.0", &mut guids).is_err());
    /// ```
    pub fn open_link_source(
        &mut self,
        path: &Path,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<DocumentId, WorkspaceError> {
        let front = self.active_document_id().ok_or_else(|| {
            WorkspaceError::Invalid(format!("link {path:?}: expected an active document"))
        })?;
        if let Some(open) = self.state.find_open_by_path(path) {
            return self.require_parameters(open, path);
        }
        let id = self.open_document(path, version, guids)?;
        self.state.send_to_background(id, front)?;
        let checked = self.require_parameters(id, path);
        if checked.is_err() {
            self.state.release_background(vec![id]);
        }
        checked
    }

    fn require_parameters(
        &self,
        id: DocumentId,
        path: &Path,
    ) -> Result<DocumentId, WorkspaceError> {
        let sources = self.parameter_link_sources();
        if sources.iter().any(|source| source.document == id.raw()) {
            return Ok(id);
        }
        Err(WorkspaceError::Invalid(format!(
            "{} has no parameters to link; expected a different document with a numeric user parameter",
            path.display()
        )))
    }
}
