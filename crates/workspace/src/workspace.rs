// SPDX-License-Identifier: GPL-2.0-only
//! Unified `Workspace` bounded-context coordinator owning open documents, preferences,
//! selection, command catalog/REPL, domain event bus, cross-document propagation, and camera.

pub use crate::types::{CameraState, WorkspaceError};
use crate::{
    derived_sources::attach_derived_sources,
    derived_tables::link_name,
    session::SaveWarning,
    workspace_io::{SaveEncodeContext, commit_bytes, decode_document, encode_for_save},
    workspace_state::{WorkspaceState, save_as_display_name},
};
use oblikovati_api::types::NewFileMetadata;
use oblikovati_foundation::{DocumentId, DocumentKind, FileIdentity, GuidSource};
use oblikovati_storage::DocumentFiles;
use std::path::{Path, PathBuf};

/// Unified Workspace Bounded-Context root coordinating open documents, events, and evaluation.
pub struct Workspace<F: DocumentFiles> {
    pub(crate) files: F,
    pub(crate) state: WorkspaceState,
}

impl<F: DocumentFiles> Workspace<F> {
    /// Construct an empty workspace over `files` with all vertical-slice commands registered.
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.documents().is_empty());
    /// ```
    pub fn new(files: F) -> Self {
        Self {
            files,
            state: WorkspaceState::new(),
        }
    }

    /// Inject a session-scoped [`GuidSource`] used when commands implicitly open component files.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// ws.set_guid_source(oblikovati_foundation::SystemGuidSource);
    /// ```
    pub fn set_guid_source(&mut self, source: impl GuidSource + 'static) {
        self.state.guid_source = Box::new(source);
    }

    /// Create and activate a fresh document of `kind` with a stamped [`oblikovati_foundation::FileIdentity`].
    ///
    /// # Example
    /// ```no_run
    /// fn create(ws: &mut oblikovati_workspace::Workspace<oblikovati_workspace::MemoryDocumentFiles>, guids: &mut dyn oblikovati_foundation::GuidSource) {
    ///     let _ = ws.create_document(oblikovati_foundation::DocumentKind::Part, "Part1", "0.170.0", guids);
    /// }
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// fn open(ws: &mut oblikovati_workspace::Workspace<oblikovati_workspace::MemoryDocumentFiles>, p: &std::path::Path, g: &mut dyn oblikovati_foundation::GuidSource) {
    ///     let _ = ws.open_document(p, "0.170.0", g);
    /// }
    /// ```
    pub fn open_document(
        &mut self,
        path: &Path,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<DocumentId, WorkspaceError> {
        let (canonical, bytes) = self.read_canonical(path)?;
        if let Some(id) = self.show_background_file(&canonical)? {
            return Ok(id);
        }
        let id = self.state.allocate_document_id()?;
        let kind = self.register_opened_document(id, &bytes, canonical, version, guids)?;
        if matches!(kind, DocumentKind::Assembly | DocumentKind::Drawing) {
            let _ = self.open_components_behind(id, version, guids)?;
        }
        Ok(id)
    }

    fn register_opened_document(
        &mut self,
        id: DocumentId,
        bytes: &[u8],
        canonical: PathBuf,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<DocumentKind, WorkspaceError> {
        let undo = self.state.preferences.options.undo_depth;
        let (mut session, camera) =
            decode_document(id, bytes, canonical.clone(), version, guids, undo)?;
        if let Some(part) = session.as_part_mut() {
            let files = &mut self.files;
            part.sync_derived_in_place(|p| attach_derived_sources(p, &canonical, files));
        }
        let kind = session.kind();
        self.finish_opened_document(id, kind, session, camera)?;
        Ok(kind)
    }

    fn finish_opened_document(
        &mut self,
        id: DocumentId,
        kind: DocumentKind,
        session: crate::OpenDocument,
        camera: Option<(CameraState, oblikovati_api::types::ProjectionTypeEnum)>,
    ) -> Result<(), WorkspaceError> {
        self.state
            .insert_opened_with_camera(id, kind, session, camera);
        self.state.auto_link_references(id);
        self.state.refresh_links(id)
    }

    /// Save an open document back to its current path.
    ///
    /// # Example
    /// ```no_run
    /// fn save(ws: &mut oblikovati_workspace::Workspace<oblikovati_workspace::MemoryDocumentFiles>, id: oblikovati_foundation::DocumentId, g: &mut dyn oblikovati_foundation::GuidSource) {
    ///     let _ = ws.save_document(id, "0.170.0", g);
    /// }
    /// ```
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
        self.save_changed_sources(id, version, guids)?;
        self.save_document_as(id, &path, version, guids)
    }

    /// Save an open document atomically to `destination`, updating its path and [`FileIdentity`].
    ///
    /// # Example
    /// ```no_run
    /// fn save_as(ws: &mut oblikovati_workspace::Workspace<oblikovati_workspace::MemoryDocumentFiles>, id: oblikovati_foundation::DocumentId, p: &std::path::Path, g: &mut dyn oblikovati_foundation::GuidSource) {
    ///     let _ = ws.save_document_as(id, p, "0.170.0", g);
    /// }
    /// ```
    pub fn save_document_as(
        &mut self,
        id: DocumentId,
        destination: &Path,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<Vec<SaveWarning>, WorkspaceError> {
        let old_name = link_name(self.state.require_document(id)?);
        let name = save_as_display_name(self.state.require_document(id)?, destination);
        let target = (destination, name.as_deref(), version);
        let (identity, bytes, warnings) = self.encode_document_for_save(id, target, None, guids)?;
        self.keep_old_version(destination)?;
        let resolved = commit_bytes(&mut self.files, destination, &bytes)?;
        self.state.finalize_save(id, resolved, identity, name);
        self.state.follow_saved_source(id, &old_name)?;
        Ok(warnings)
    }

    fn encode_document_for_save(
        &mut self,
        id: DocumentId,
        (destination, display_name_override, version): (&Path, Option<&str>, &str),
        copy: Option<&NewFileMetadata>,
        guids: &mut dyn GuidSource,
    ) -> Result<(FileIdentity, Vec<u8>, Vec<SaveWarning>), WorkspaceError> {
        let express = self.state.refresh_express_view(id);
        let (views, mut warnings) = self.views_for_save((id, destination), version, guids)?;
        let (identity, bytes) = encode_open_document(
            &self.state,
            id,
            (display_name_override, copy, version),
            views.as_ref(),
            guids,
        )?;
        warnings.extend(express);
        Ok((identity, bytes, warnings))
    }
}

fn encode_open_document(
    state: &WorkspaceState,
    id: DocumentId,
    (display_name_override, copy, version): (Option<&str>, Option<&NewFileMetadata>, &str),
    views: Option<&oblikovati_drawing::SavedDrawingViews>,
    guids: &mut dyn GuidSource,
) -> Result<(FileIdentity, Vec<u8>), WorkspaceError> {
    let (cam, proj) = state.camera_for_document(id);
    let ctx = SaveEncodeContext {
        display_name_override,
        copy,
        version,
        guids,
        views,
        camera: (&cam, proj),
        picture: state.session_scalars.document_pictures.get(&id),
    };
    encode_for_save(state.require_document(id)?, ctx)
}

impl<F: DocumentFiles> Workspace<F> {
    /// Save a copy of an open document to `destination` without changing its live path or identity.
    /// The copy is a new file, thus it has an identity of its own.
    pub(crate) fn save_document_copy(
        &mut self,
        id: DocumentId,
        (destination, metadata): (&Path, &NewFileMetadata),
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<Vec<SaveWarning>, WorkspaceError> {
        let name = save_as_display_name(self.state.require_document(id)?, destination);
        let given = Some(metadata.display_name.as_str()).filter(|name| !name.is_empty());
        let target = (destination, given.or(name.as_deref()), version);
        let (_identity, bytes, warnings) =
            self.encode_document_for_save(id, target, Some(metadata), guids)?;
        let _ = commit_bytes(&mut self.files, destination, &bytes)?;
        Ok(warnings)
    }

    /// Switch active document focus and emit [`DomainEvent::ActiveDocumentChanged`].
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.set_active_document(oblikovati_foundation::DocumentId::new(1).unwrap());
    /// ```
    pub fn set_active_document(&mut self, id: DocumentId) -> Result<(), WorkspaceError> {
        self.state.set_active_document(id)
    }

    /// Close an open document, cleaning selection, dependencies, and updating focus.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.close_document(oblikovati_foundation::DocumentId::new(1).unwrap(), false);
    /// ```
    pub fn close_document(
        &mut self,
        id: DocumentId,
        force: bool,
    ) -> Result<DocumentKind, WorkspaceError> {
        self.state.close_document(id, force)
    }

    /// Link upstream document `source` to downstream consumer `consumer` under `reference`.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// ws.link_documents(oblikovati_foundation::DocumentId::new(1).unwrap(), oblikovati_foundation::DocumentId::new(2).unwrap(), "part.opd");
    /// ```
    pub fn link_documents(
        &mut self,
        source: DocumentId,
        consumer: DocumentId,
        reference: impl Into<String>,
    ) -> Result<(), WorkspaceError> {
        self.state
            .link_documents(source, consumer, reference.into())
    }

    /// Clear all selections and emit [`DomainEvent::SelectionChanged`] if non-empty.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.clear_selection();
    /// ```
    pub fn clear_selection(&mut self) -> bool {
        self.state.clear_selection()
    }

    /// Inspect the certified preview coordinates and residual bounds of an active `sketch.planMove` token (#4171).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.preview_pending_sketch_move("move-1").is_none());
    /// ```
    pub fn preview_pending_sketch_move(
        &self,
        token: &str,
    ) -> Option<crate::host::CertifiedMovePreview> {
        self.state
            .session_scalars
            .sketch
            .pending_sketch_moves
            .get(token)
            .map(crate::host::CertifiedMovePreview::from_plan)
    }

    /// Update live window frame dimensions reported by `windows.listFrames`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.set_window_frame(1440, 900);
    /// ```
    pub fn set_window_frame(&mut self, width: i64, height: i64) {
        self.state.shell.update_window_frame(width, height);
    }

    /// Return the current shell status-bar text.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.status_text(), "Ready");
    /// ```
    pub fn status_text(&self) -> &str {
        &self.state.shell.status_text
    }

    /// Update the shell status-bar text reported by `status.getText`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.set_status_text("Applied");
    /// assert_eq!(ws.status_text(), "Applied");
    /// ```
    pub fn set_status_text(&mut self, text: impl Into<String>) {
        self.state.shell.status_text = text.into();
    }

    pub(crate) fn open_document_with_session_guids(
        &mut self,
        path: &Path,
        version: &str,
    ) -> Result<DocumentId, WorkspaceError> {
        self.with_session_guids(|ws, guids| ws.open_document(path, version, guids))
    }

    /// Lend the GUID source of the session to a call that also changes the workspace.
    pub(crate) fn with_session_guids<R>(
        &mut self,
        call: impl FnOnce(&mut Self, &mut dyn GuidSource) -> R,
    ) -> R {
        let system = Box::new(oblikovati_foundation::SystemGuidSource);
        let mut guids = std::mem::replace(&mut self.state.guid_source, system);
        let result = call(self, guids.as_mut());
        self.state.guid_source = guids;
        result
    }

    pub(crate) fn read_canonical(
        &mut self,
        path: &Path,
    ) -> Result<(PathBuf, Vec<u8>), WorkspaceError> {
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
