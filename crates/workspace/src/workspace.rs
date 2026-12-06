// SPDX-License-Identifier: GPL-2.0-only
//! Unified `Workspace` bounded-context coordinator owning open documents, preferences,
//! selection, command catalog/REPL, domain event bus, cross-document propagation, and camera.

pub use crate::types::{CameraState, WorkspaceError};
use crate::{
    events::{DomainEvent, DomainEventBus},
    preferences::WorkspacePreferences,
    project::DesignProject,
    propagation::WorkspaceDependencies,
    selection::{SelectionEngine, SelectionItem},
    session::{DocumentSession, OpenDocument, PresentationDocument, SaveWarning},
    workspace_catalog::build_command_runtime,
    workspace_io::{commit_bytes, decode_document, encode_for_save},
};
use oblikovati_assembly::AssemblyDocument;
use oblikovati_command_core::{CommandCatalog, CommandRepl, KeyboardRouter};
use oblikovati_drawing::DrawingDocument;
use oblikovati_foundation::{Document, DocumentId, DocumentKind, FileIdentity, GuidSource};
use oblikovati_part::{EvaluatedPart, PartDocument};
use oblikovati_storage::DocumentFiles;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
};

/// Unified Workspace Bounded-Context root coordinating open documents, events, and evaluation.
pub struct Workspace<F: DocumentFiles> {
    files: F,
    project: DesignProject,
    pub(crate) documents: BTreeMap<DocumentId, OpenDocument>,
    active_document: Option<DocumentId>,
    next_document_id: u64,
    selection: SelectionEngine,
    pub(crate) preferences: WorkspacePreferences,
    repl: CommandRepl,
    router: KeyboardRouter,
    pub(crate) events: DomainEventBus,
    pub(crate) dependencies: WorkspaceDependencies,
    camera: CameraState,
}

impl<F: DocumentFiles> Workspace<F> {
    /// Construct an empty workspace over `files` with all vertical-slice commands registered.
    pub fn new(files: F) -> Self {
        let (repl, router) = build_command_runtime();
        Self {
            files,
            project: DesignProject::default(),
            documents: BTreeMap::new(),
            active_document: None,
            next_document_id: 1,
            selection: SelectionEngine::new(),
            preferences: WorkspacePreferences::default(),
            repl,
            router,
            events: DomainEventBus::new(),
            dependencies: WorkspaceDependencies::new(),
            camera: CameraState::default(),
        }
    }

    pub fn files(&self) -> &F {
        &self.files
    }

    pub fn files_mut(&mut self) -> &mut F {
        &mut self.files
    }

    pub fn project(&self) -> &DesignProject {
        &self.project
    }

    pub fn project_mut(&mut self) -> &mut DesignProject {
        &mut self.project
    }

    pub fn preferences(&self) -> &WorkspacePreferences {
        &self.preferences
    }

    pub fn preferences_mut(&mut self) -> &mut WorkspacePreferences {
        &mut self.preferences
    }

    pub fn selection(&self) -> &SelectionEngine {
        &self.selection
    }

    pub fn catalog(&self) -> &CommandCatalog {
        self.repl.catalog()
    }

    pub fn repl(&self) -> &CommandRepl {
        &self.repl
    }

    pub fn repl_mut(&mut self) -> &mut CommandRepl {
        &mut self.repl
    }

    pub fn router(&self) -> &KeyboardRouter {
        &self.router
    }

    pub fn events(&self) -> &DomainEventBus {
        &self.events
    }

    pub fn events_mut(&mut self) -> &mut DomainEventBus {
        &mut self.events
    }

    pub fn dependencies(&self) -> &WorkspaceDependencies {
        &self.dependencies
    }

    pub fn dependencies_mut(&mut self) -> &mut WorkspaceDependencies {
        &mut self.dependencies
    }

    pub fn camera(&self) -> &CameraState {
        &self.camera
    }

    pub fn camera_mut(&mut self) -> &mut CameraState {
        &mut self.camera
    }

    pub fn active_document_id(&self) -> Option<DocumentId> {
        self.active_document
    }

    pub fn documents(&self) -> &BTreeMap<DocumentId, OpenDocument> {
        &self.documents
    }

    pub fn document(&self, id: DocumentId) -> Option<&OpenDocument> {
        self.documents.get(&id)
    }

    pub fn document_mut(&mut self, id: DocumentId) -> Option<&mut OpenDocument> {
        self.documents.get_mut(&id)
    }

    pub fn active_document(&self) -> Option<&OpenDocument> {
        self.active_document.and_then(|id| self.documents.get(&id))
    }

    /// Create and activate a fresh document of `kind` with a stamped [`FileIdentity`].
    pub fn create_document(
        &mut self,
        kind: DocumentKind,
        display_name: impl Into<String>,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<DocumentId, WorkspaceError> {
        let identity = FileIdentity::new(version, guids)
            .map_err(|e| WorkspaceError::Identity(e.to_string()))?;
        let id = self.allocate_document_id()?;
        let undo = self.preferences.options.undo_depth;
        let session = new_session(id, kind, display_name.into(), identity, undo);
        self.insert_opened(id, kind, session);
        Ok(id)
    }

    /// Open a document from storage, activate it, and automatically link any open references.
    pub fn open_document(
        &mut self,
        path: &Path,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<DocumentId, WorkspaceError> {
        let (canonical, bytes) = self.read_canonical(path)?;
        let id = self.allocate_document_id()?;
        let undo = self.preferences.options.undo_depth;
        let session = decode_document(id, &bytes, canonical, version, guids, undo)?;
        let kind = session.kind();
        self.insert_opened(id, kind, session);
        self.auto_link_references(id);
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
        let name = save_as_display_name(self.require_document(id)?, destination);
        let snap = self.linked_part_snapshot(id);
        let doc = self.documents.get(&id).ok_or_else(|| not_open_err(id))?;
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
        self.finalize_save(id, resolved, identity, name);
        Ok(warnings)
    }

    /// Switch active document focus and emit [`DomainEvent::ActiveDocumentChanged`].
    pub fn set_active_document(&mut self, id: DocumentId) -> Result<(), WorkspaceError> {
        self.require_document(id)?;
        let previous = self.active_document;
        if previous == Some(id) {
            return Ok(());
        }
        self.active_document = Some(id);
        self.events.publish(DomainEvent::ActiveDocumentChanged {
            previous,
            current: Some(id),
        });
        Ok(())
    }

    /// Close an open document, cleaning selection, dependencies, and updating focus.
    pub fn close_document(
        &mut self,
        id: DocumentId,
        force: bool,
    ) -> Result<DocumentKind, WorkspaceError> {
        let doc = self.require_document(id)?;
        if !force && doc.is_dirty() {
            return Err(WorkspaceError::Invalid(format!(
                "close document {}: unsaved changes present (pass force=true to discard)",
                id.raw()
            )));
        }
        let removed = self.documents.remove(&id).expect("checked present");
        let kind = removed.kind();
        self.after_document_closed(id, kind);
        Ok(kind)
    }

    /// Link upstream document `source` to downstream consumer `consumer` under `reference`.
    pub fn link_documents(
        &mut self,
        source: DocumentId,
        consumer: DocumentId,
        reference: impl Into<String>,
    ) -> Result<(), WorkspaceError> {
        self.require_document(source)?;
        self.require_document(consumer)?;
        self.dependencies.link(source, consumer, reference);
        Ok(())
    }

    /// Select one entity through [`SelectionEngine`] and emit [`DomainEvent::SelectionChanged`].
    pub fn select_single(&mut self, item: SelectionItem) -> bool {
        let accepted = self.selection.select_single(item);
        if accepted {
            self.events.publish(DomainEvent::SelectionChanged {
                count: self.selection.items().len(),
            });
        }
        accepted
    }

    /// Clear all selections and emit [`DomainEvent::SelectionChanged`] if non-empty.
    pub fn clear_selection(&mut self) -> bool {
        if !self.selection.clear() {
            return false;
        }
        self.events
            .publish(DomainEvent::SelectionChanged { count: 0 });
        true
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

    fn insert_opened(&mut self, id: DocumentId, kind: DocumentKind, session: OpenDocument) {
        let previous = self.active_document;
        self.documents.insert(id, session);
        self.active_document = Some(id);
        self.events
            .publish(DomainEvent::DocumentOpened { id, kind });
        self.events.publish(DomainEvent::ActiveDocumentChanged {
            previous,
            current: Some(id),
        });
    }

    fn after_document_closed(&mut self, id: DocumentId, kind: DocumentKind) {
        self.dependencies.remove_document(id);
        if self.selection.remove_document(id) {
            self.events.publish(DomainEvent::SelectionChanged {
                count: self.selection.items().len(),
            });
        }
        self.events
            .publish(DomainEvent::DocumentClosed { id, kind });
        if self.active_document == Some(id) {
            let next = self.documents.keys().next_back().copied();
            self.active_document = next;
            self.events.publish(DomainEvent::ActiveDocumentChanged {
                previous: Some(id),
                current: next,
            });
        }
    }

    fn finalize_save(
        &mut self,
        id: DocumentId,
        resolved: PathBuf,
        identity: FileIdentity,
        name_override: Option<String>,
    ) {
        if let Some(doc) = self.documents.get_mut(&id) {
            if let Some(name) = name_override {
                doc.set_display_name(name);
            }
            doc.adopt_saved(resolved, identity);
        }
    }

    fn linked_part_snapshot(&self, id: DocumentId) -> Option<Arc<EvaluatedPart>> {
        let source = self.dependencies.primary_source_of(id)?;
        self.dependencies.part_snapshot(source).cloned()
    }

    fn auto_link_references(&mut self, opened_id: DocumentId) {
        let Some(doc) = self.documents.get(&opened_id) else {
            return;
        };
        let refs = collect_document_references(doc);
        let dir = doc.path().and_then(Path::parent).map(Path::to_path_buf);
        for reference in refs {
            if let Some(source) = self.find_open_by_reference(&reference, dir.as_deref()) {
                self.dependencies.link(source, opened_id, reference);
            }
        }
    }

    fn find_open_by_reference(&self, reference: &str, dir: Option<&Path>) -> Option<DocumentId> {
        let resolved = self.project.resolve_reference(reference, dir);
        self.documents.iter().find_map(|(&id, doc)| {
            let path = doc.path()?;
            let matched = resolved
                .candidates
                .iter()
                .any(|cand| cand == path || path.ends_with(reference));
            matched.then_some(id)
        })
    }

    fn allocate_document_id(&mut self) -> Result<DocumentId, WorkspaceError> {
        let raw = self.next_document_id;
        self.next_document_id += 1;
        DocumentId::new(raw).map_err(Into::into)
    }
}

fn not_open_err(id: DocumentId) -> WorkspaceError {
    WorkspaceError::NotFound(format!("document {}: not open", id.raw()))
}

fn wrap_new<D: Document>(mut doc: D, id: FileIdentity, undo: usize) -> Box<DocumentSession<D>> {
    doc.base_mut().set_guid(id.internal_name);
    Box::new(DocumentSession::new(doc, None, id, undo, false))
}

fn new_session(
    id: DocumentId,
    kind: DocumentKind,
    name: String,
    identity: FileIdentity,
    undo: usize,
) -> OpenDocument {
    use DocumentKind::{Assembly, Drawing, Part, Presentation};
    match kind {
        Part => OpenDocument::Part(wrap_new(PartDocument::new(id, name), identity, undo)),
        Assembly => {
            OpenDocument::Assembly(wrap_new(AssemblyDocument::new(id, name), identity, undo))
        }
        Drawing => {
            OpenDocument::Drawing(wrap_new(DrawingDocument::with_id(id, name), identity, undo))
        }
        Presentation => OpenDocument::Presentation(wrap_new(
            PresentationDocument::new(id, name),
            identity,
            undo,
        )),
    }
}

fn collect_document_references(doc: &OpenDocument) -> Vec<String> {
    match doc {
        OpenDocument::Assembly(s) => s
            .document()
            .occurrences()
            .iter()
            .map(|o| o.component.clone())
            .collect(),
        OpenDocument::Drawing(s) => {
            let r = s.document().model_reference().trim();
            if r.is_empty() {
                Vec::new()
            } else {
                vec![r.to_owned()]
            }
        }
        OpenDocument::Part(_) | OpenDocument::Presentation(_) => Vec::new(),
    }
}

fn save_as_display_name(doc: &OpenDocument, destination: &Path) -> Option<String> {
    let current = doc.display_name();
    let old_stem = doc
        .path()
        .and_then(Path::file_stem)
        .and_then(|s| s.to_str());
    let should_rename = current.is_empty() || old_stem.is_some_and(|stem| stem == current);
    if !should_rename {
        return None;
    }
    destination
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}
