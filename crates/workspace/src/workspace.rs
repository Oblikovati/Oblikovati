// SPDX-License-Identifier: GPL-2.0-only
//! Unified `Workspace` bounded-context coordinator owning open documents, preferences,
//! selection, command catalog/REPL, domain event bus, cross-document propagation, and camera.

pub use crate::types::{CameraState, WorkspaceError};
use crate::{
    events::DomainEventBus,
    preferences::WorkspacePreferences,
    project::DesignProject,
    propagation::WorkspaceDependencies,
    selection::{SelectionEngine, SelectionItem},
    session::{OpenDocument, SaveWarning},
    workspace_io::{commit_bytes, decode_document, encode_for_save},
    workspace_state::{WorkspaceState, save_as_display_name},
};
use oblikovati_api::types::DisplayModeEnum;
use oblikovati_command_core::{CommandCatalog, CommandRepl, KeyboardRouter};
use oblikovati_foundation::{DocumentId, DocumentKind, GuidSource};
use oblikovati_storage::DocumentFiles;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// Unified Workspace Bounded-Context root coordinating open documents, events, and evaluation.
pub struct Workspace<F: DocumentFiles> {
    files: F,
    pub(crate) state: WorkspaceState,
}

impl<F: DocumentFiles> Workspace<F> {
    /// Construct an empty workspace over `files` with all vertical-slice commands registered.
    pub fn new(files: F) -> Self {
        Self {
            files,
            state: WorkspaceState::new(),
        }
    }

    pub fn files(&self) -> &F {
        &self.files
    }

    pub fn files_mut(&mut self) -> &mut F {
        &mut self.files
    }

    pub fn project(&self) -> &DesignProject {
        &self.state.project
    }

    pub fn project_mut(&mut self) -> &mut DesignProject {
        &mut self.state.project
    }

    pub fn preferences(&self) -> &WorkspacePreferences {
        &self.state.preferences
    }

    pub fn preferences_mut(&mut self) -> &mut WorkspacePreferences {
        &mut self.state.preferences
    }

    pub fn selection(&self) -> &SelectionEngine {
        &self.state.selection
    }

    pub fn catalog(&self) -> &CommandCatalog {
        self.state.catalog()
    }

    pub fn repl(&self) -> &CommandRepl {
        &self.state.repl
    }

    pub fn repl_mut(&mut self) -> &mut CommandRepl {
        self.state.repl_mut()
    }

    pub fn router(&self) -> &KeyboardRouter {
        &self.state.router
    }

    pub fn events(&self) -> &DomainEventBus {
        &self.state.events
    }

    pub fn events_mut(&mut self) -> &mut DomainEventBus {
        &mut self.state.events
    }

    pub fn dependencies(&self) -> &WorkspaceDependencies {
        &self.state.dependencies
    }

    pub fn dependencies_mut(&mut self) -> &mut WorkspaceDependencies {
        &mut self.state.dependencies
    }

    pub fn camera(&self) -> &CameraState {
        self.state.camera()
    }

    pub fn camera_mut(&mut self) -> &mut CameraState {
        self.state.camera_mut()
    }

    pub fn display_mode(&self) -> DisplayModeEnum {
        self.state.display_mode()
    }

    pub fn set_display_mode(&mut self, mode: DisplayModeEnum) {
        self.state.set_display_mode(mode);
    }

    pub fn active_document_id(&self) -> Option<DocumentId> {
        self.state.active_document_id()
    }

    pub fn documents(&self) -> &BTreeMap<DocumentId, OpenDocument> {
        self.state.documents()
    }

    pub fn document(&self, id: DocumentId) -> Option<&OpenDocument> {
        self.state.document(id)
    }

    pub fn document_mut(&mut self, id: DocumentId) -> Option<&mut OpenDocument> {
        self.state.document_mut(id)
    }

    pub fn active_document(&self) -> Option<&OpenDocument> {
        self.state.active_document()
    }

    /// Create and activate a fresh document of `kind` with a stamped [`FileIdentity`].
    pub fn create_document(
        &mut self,
        kind: DocumentKind,
        display_name: impl Into<String>,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<DocumentId, WorkspaceError> {
        self.state
            .create_document(kind, display_name.into(), version, guids)
    }

    /// Open a document from storage, activate it, and automatically link any open references.
    pub fn open_document(
        &mut self,
        path: &Path,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<DocumentId, WorkspaceError> {
        let (canonical, bytes) = self.read_canonical(path)?;
        let id = self.state.allocate_document_id()?;
        let undo = self.state.preferences.options.undo_depth;
        let session = decode_document(id, &bytes, canonical, version, guids, undo)?;
        let kind = session.kind();
        self.state.insert_opened(id, kind, session);
        self.state.auto_link_references(id);
        Ok(id)
    }

    /// Save an open document back to its current path.
    pub fn save_document(
        &mut self,
        id: DocumentId,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<Vec<SaveWarning>, WorkspaceError> {
        let path = self
            .state
            .require_document(id)?
            .path()
            .map(Path::to_path_buf)
            .ok_or_else(|| WorkspaceError::Invalid("save: document has no path yet".into()))?;
        self.save_document_as(id, &path, version, guids)
    }

    /// Save an open document atomically to `destination`, updating its path and [`FileIdentity`].
    pub fn save_document_as(
        &mut self,
        id: DocumentId,
        destination: &Path,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<Vec<SaveWarning>, WorkspaceError> {
        let name = save_as_display_name(self.state.require_document(id)?, destination);
        let snap = self.state.linked_part_snapshot(id);
        let doc = self.state.require_document(id)?;
        let (identity, bytes, warnings) = encode_for_save(
            doc,
            destination,
            name.as_deref(),
            version,
            guids,
            &mut self.files,
            snap.as_deref(),
        )?;
        let resolved = commit_bytes(&mut self.files, destination, &bytes)?;
        self.state.finalize_save(id, resolved, identity, name);
        Ok(warnings)
    }

    /// Save a copy of an open document to `destination` without changing its live path or identity.
    pub(crate) fn save_document_copy(
        &mut self,
        id: DocumentId,
        destination: &Path,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<Vec<SaveWarning>, WorkspaceError> {
        let name = save_as_display_name(self.state.require_document(id)?, destination);
        let snap = self.state.linked_part_snapshot(id);
        let doc = self.state.require_document(id)?;
        let (_identity, bytes, warnings) = encode_for_save(
            doc,
            destination,
            name.as_deref(),
            version,
            guids,
            &mut self.files,
            snap.as_deref(),
        )?;
        let _ = commit_bytes(&mut self.files, destination, &bytes)?;
        Ok(warnings)
    }

    /// Switch active document focus and emit [`DomainEvent::ActiveDocumentChanged`].
    pub fn set_active_document(&mut self, id: DocumentId) -> Result<(), WorkspaceError> {
        self.state.set_active_document(id)
    }

    /// Close an open document, cleaning selection, dependencies, and updating focus.
    pub fn close_document(
        &mut self,
        id: DocumentId,
        force: bool,
    ) -> Result<DocumentKind, WorkspaceError> {
        self.state.close_document(id, force)
    }

    /// Link upstream document `source` to downstream consumer `consumer` under `reference`.
    pub fn link_documents(
        &mut self,
        source: DocumentId,
        consumer: DocumentId,
        reference: impl Into<String>,
    ) -> Result<(), WorkspaceError> {
        self.state
            .link_documents(source, consumer, reference.into())
    }

    /// Select one entity through [`SelectionEngine`] and emit [`DomainEvent::SelectionChanged`].
    pub fn select_single(&mut self, item: SelectionItem) -> bool {
        self.state.select_single(item)
    }

    /// Clear all selections and emit [`DomainEvent::SelectionChanged`] if non-empty.
    pub fn clear_selection(&mut self) -> bool {
        self.state.clear_selection()
    }

    fn read_canonical(&mut self, path: &Path) -> Result<(PathBuf, Vec<u8>), WorkspaceError> {
        let canonical = self
            .files
            .canonical_path(path)
            .map_err(|e| WorkspaceError::Io(e.to_string()))?;
        let bytes = self
            .files
            .read(&canonical)
            .map_err(|e| WorkspaceError::Io(e.to_string()))?;
        Ok((canonical, bytes))
    }
}
