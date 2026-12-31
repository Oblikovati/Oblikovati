// SPDX-License-Identifier: GPL-2.0-only
//! Copy surfaces and curves of a part to the clipboard of the application, and paste them (#4405).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_foundation::{DatumFeatureId, DocumentId};
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// Keep the bodies of the part `document` with these keys for a paste. Without a key, or with an
    /// error, the clipboard keeps its objects.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let part = DocumentId::new(7).unwrap();
    /// assert!(ws.copy_objects(part, &["00".into()]).is_err(), "no part is open");
    /// ```
    pub fn copy_objects(
        &mut self,
        document: DocumentId,
        body_keys: &[String],
    ) -> Result<(), WorkspaceError> {
        if body_keys.is_empty() {
            return Ok(());
        }
        let evaluated = self.evaluate_part(document)?;
        let part = self.state.require_part(document)?.document();
        let copied = part.copied_objects(&evaluated, body_keys)?;
        self.state.aux.copied_objects = Some(copied);
        Ok(())
    }

    /// Paste the copied objects into the part `document` as one undo step. The clipboard keeps them.
    /// Returns the new features.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let part = DocumentId::new(7).unwrap();
    /// assert!(ws.paste_objects(part).unwrap().is_empty(), "nothing was copied");
    /// ```
    pub fn paste_objects(
        &mut self,
        document: DocumentId,
    ) -> Result<Vec<DatumFeatureId>, WorkspaceError> {
        let Some(copied) = self.state.aux.copied_objects.take() else {
            return Ok(Vec::new());
        };
        let pasted = self
            .state
            .edit_part(document, "Paste", |part| part.paste_objects(&copied));
        self.state.aux.copied_objects = Some(copied);
        Ok(pasted?.0)
    }
}
