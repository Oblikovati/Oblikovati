// SPDX-License-Identifier: GPL-2.0-only
//! The components that an open assembly needs in memory, without a window of their own (#4433).

use crate::{
    types::WorkspaceError, workspace::Workspace,
    workspace_document_lookup::collect_document_references, workspace_state::WorkspaceState,
};
use oblikovati_foundation::{DocumentId, DocumentKind, GuidSource};
use oblikovati_storage::DocumentFiles;
use std::path::{Path, PathBuf};

impl<F: DocumentFiles> Workspace<F> {
    /// Whether `id` is open only because another document uses it. The window shows no tab for it
    /// until the user opens it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// assert!(!ws.is_background_document(id));
    /// ```
    pub fn is_background_document(&self, id: DocumentId) -> bool {
        self.state.is_background(id)
    }

    /// Show the document of a file that is in memory for an assembly, in place of a second copy.
    pub(crate) fn show_background_file(
        &mut self,
        path: &Path,
    ) -> Result<Option<DocumentId>, WorkspaceError> {
        let known = self.state.find_open_by_path(path);
        let known = known.filter(|id| self.state.is_background(*id));
        if let Some(id) = known {
            self.state.set_active_document(id)?;
        }
        Ok(known)
    }

    /// Open the components of an assembly, or the models of a drawing, that are not open. One
    /// without a file stays unresolved, and each use of its geometry refuses it by name.
    pub(crate) fn open_components_behind(
        &mut self,
        consumer: DocumentId,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<Vec<DocumentId>, WorkspaceError> {
        let folder = self.state.folder_of(consumer);
        self.open_references_behind((consumer, folder.as_deref()), version, guids)
    }

    /// Open the documents that `consumer` names, with `folder` as the start of their names.
    pub(crate) fn open_references_behind(
        &mut self,
        (consumer, folder): (DocumentId, Option<&Path>),
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<Vec<DocumentId>, WorkspaceError> {
        let front = self.state.active_document_id().unwrap_or(consumer);
        let refs = collect_document_references(self.state.require_document(consumer)?);
        let ctx = (consumer, front, folder);
        let mut components = Vec::new();
        for reference in refs {
            let one = self.open_one_reference_behind(ctx, &reference, version, guids)?;
            components.extend(one);
        }
        self.state.relink_document_references(consumer);
        Ok(components)
    }

    fn open_one_reference_behind(
        &mut self,
        (consumer, front, folder): (DocumentId, DocumentId, Option<&Path>),
        reference: &str,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<Option<DocumentId>, WorkspaceError> {
        if let Some(open) = self.state.find_open_by_reference(reference, folder) {
            return Ok(Some(open));
        }
        let Some(path) = self.existing_component_file(reference, folder) else {
            return Ok(None);
        };
        let opened = self.open_document(&path, version, guids);
        self.keep_behind(opened, front, consumer)
    }

    /// A sheet names the model of each view that it cannot show, thus a drawing opens without it.
    fn keep_behind(
        &mut self,
        opened: Result<DocumentId, WorkspaceError>,
        front: DocumentId,
        consumer: DocumentId,
    ) -> Result<Option<DocumentId>, WorkspaceError> {
        match opened {
            Ok(id) => {
                self.state.send_to_background(id, front)?;
                Ok(Some(id))
            }
            Err(_) if self.is_drawing(consumer) => Ok(None),
            Err(cause) => Err(cause),
        }
    }

    fn is_drawing(&self, id: DocumentId) -> bool {
        let document = self.state.document(id);
        document.is_some_and(|it| it.kind() == DocumentKind::Drawing)
    }

    fn existing_component_file(
        &mut self,
        reference: &str,
        folder: Option<&Path>,
    ) -> Option<PathBuf> {
        let resolved = self.state.project.resolve_reference(reference, folder);
        let raw = PathBuf::from(reference);
        let mut files = resolved.candidates.into_iter().chain([raw]);
        files.find(|path| self.files.canonical_path(path).is_ok())
    }
}

impl WorkspaceState {
    pub(crate) fn is_background(&self, id: DocumentId) -> bool {
        self.session_scalars.background_documents.contains(&id)
    }

    /// Keep `id` in memory only, and put `front` in front again.
    pub(crate) fn send_to_background(
        &mut self,
        id: DocumentId,
        front: DocumentId,
    ) -> Result<(), WorkspaceError> {
        self.set_active_document(front)?;
        let session = &mut self.session_scalars;
        session.activation_order.retain(|known| *known != id);
        session.background_documents.insert(id);
        Ok(())
    }

    /// Close the documents of `sources` that nothing uses now. One with changes that are not
    /// saved gets its window, because a close would lose them.
    pub(crate) fn release_background(&mut self, sources: Vec<DocumentId>) {
        for id in sources {
            if !self.is_background(id) || self.has_consumer(id) {
                continue;
            }
            self.session_scalars.background_documents.remove(&id);
            // The refusal of a changed document is the wanted result: it stays open.
            let closed: Result<DocumentKind, _> = self.close_document(id, false);
            if closed.is_err() {
                self.show_changed_component(id);
            }
        }
    }

    fn show_changed_component(&mut self, id: DocumentId) {
        if self.session_scalars.active_document.is_some() {
            self.session_scalars.activation_order.insert(0, id);
            return;
        }
        let shown = self.set_active_document(id);
        debug_assert!(shown.is_ok(), "{shown:?}: the document is open");
    }

    fn has_consumer(&self, id: DocumentId) -> bool {
        self.dependencies
            .edges()
            .iter()
            .any(|edge| edge.source == id)
    }
}
