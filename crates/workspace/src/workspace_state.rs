// SPDX-License-Identifier: GPL-2.0-only
//! Non-generic core state owned by [`crate::Workspace`] so wire routing, lifecycle,
//! selection, preferences, events, and propagation compile once without `<F>` monomorphization.

pub use crate::types::CertifiedMoveScope;
pub(crate) use crate::types::PendingSketchMovePlan;
use crate::{
    events::{DomainEvent, DomainEventBus},
    preferences::WorkspacePreferences,
    project::DesignProject,
    propagation::WorkspaceDependencies,
    selection::{SelectionEngine, SelectionItem},
    session::{DocumentSession, OpenDocument, PresentationDocument},
    shell_state::ShellHostState,
    types::{CameraState, WorkspaceError, WorkspaceSessionScalars},
    workspace_catalog::build_command_runtime,
};
use oblikovati_api::types::{
    DisplayModeEnum, Environment, ORTHOGRAPHIC_PROJECTION, ProjectionTypeEnum,
};
use oblikovati_assembly::AssemblyDocument;
use oblikovati_command_core::{CatalogState, CommandCatalog, CommandRepl, KeyboardRouter, Keymap};
use oblikovati_drawing::DrawingDocument;
use oblikovati_foundation::{
    Document, DocumentId, DocumentKind, FileIdentity, GuidSource, SystemGuidSource,
};
use oblikovati_part::{EvaluatedPart, PartDocument};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
};

/// Non-generic core state backing [`crate::Workspace`].
pub(crate) struct WorkspaceState {
    pub(crate) project: DesignProject,
    pub(crate) documents: BTreeMap<DocumentId, OpenDocument>,
    pub(crate) selection: SelectionEngine,
    pub(crate) preferences: WorkspacePreferences,
    pub(crate) repl: CommandRepl,
    pub(crate) router: KeyboardRouter,
    pub(crate) events: DomainEventBus,
    pub(crate) dependencies: WorkspaceDependencies,
    pub(crate) camera: CameraState,
    pub(crate) shell: ShellHostState,
    pub(crate) session_scalars: WorkspaceSessionScalars,
    pub(crate) in_place: Option<crate::in_place_session::InPlaceSession>,
    pub(crate) studio_lighting: crate::host::studio_lighting::StudioLightingState,
    pub(crate) live_clipping: crate::host::live_clipping::LiveClippingState,
    pub(crate) guid_source: Box<dyn GuidSource>,
    pub(crate) host_ext: crate::host::HostExtState,
    pub(crate) wire_extensions: crate::wire_extensions::WorkspaceWireExtensions,
    pub(crate) addin_events: crate::addin_events::AddInEventQueue,
    pub(crate) client_graphics: crate::client_graphics::ClientGraphicsStore,
    /// The drawing as it was at Copy Sheet, with the index of the sheet.
    pub(crate) copied_sheet: Option<(oblikovati_drawing::DrawingDocument, usize)>,
}

impl WorkspaceState {
    pub(crate) fn new() -> Self {
        let (repl, router) = build_command_runtime();
        let keymap = Keymap::of_router(&router).expect("the default chords are conflict-free");
        let mut state = Self {
            project: DesignProject::default(),
            documents: BTreeMap::new(),
            selection: SelectionEngine::new(),
            preferences: WorkspacePreferences {
                keymap: Arc::new(keymap),
                ..Default::default()
            },
            repl,
            router,
            events: DomainEventBus::new(),
            dependencies: WorkspaceDependencies::new(),
            camera: CameraState::default(),
            shell: ShellHostState::default(),
            session_scalars: WorkspaceSessionScalars::default(),
            in_place: None,
            studio_lighting: Default::default(),
            live_clipping: Default::default(),
            guid_source: Box::new(SystemGuidSource),
            host_ext: crate::host::HostExtState::default(),
            wire_extensions: crate::wire_extensions::WorkspaceWireExtensions::default(),
            addin_events: Default::default(),
            client_graphics: Default::default(),
            copied_sheet: None,
        };
        state.sync_catalog_state();
        state
    }

    pub(crate) fn active_environment(&self) -> Environment {
        self.session_scalars.active_environment
    }
    pub(crate) fn set_active_environment(&mut self, env: Environment) {
        let changed = self.session_scalars.active_environment != env;
        self.session_scalars.active_environment = env;
        self.sync_catalog_state();
        if changed {
            self.announce_environment();
        }
    }
    pub(crate) fn sync_catalog_state(&mut self) {
        let active_document_kind = self
            .session_scalars
            .active_document
            .and_then(|id| self.documents.get(&id))
            .map(OpenDocument::kind);
        let state = CatalogState {
            has_active_document: active_document_kind.is_some(),
            active_document_kind,
            active_environment: self.session_scalars.active_environment,
            has_selection: !self.selection.items().is_empty(),
        };
        self.repl.catalog_mut().set_catalog_state(state);
    }
    pub(crate) fn catalog(&self) -> &CommandCatalog {
        self.repl.catalog()
    }
    pub(crate) fn catalog_mut(&mut self) -> &mut CommandCatalog {
        self.repl.catalog_mut()
    }
    pub(crate) fn repl_mut(&mut self) -> &mut CommandRepl {
        if self.repl.active_tool().is_none() {
            self.refresh_part_tool_factories();
        }
        &mut self.repl
    }
    pub(crate) fn preferences(&self) -> &WorkspacePreferences {
        &self.preferences
    }
    pub(crate) fn preferences_mut(&mut self) -> &mut WorkspacePreferences {
        &mut self.preferences
    }
    pub(crate) fn events_mut(&mut self) -> &mut DomainEventBus {
        &mut self.events
    }

    pub(crate) fn dependencies(&self) -> &WorkspaceDependencies {
        &self.dependencies
    }

    pub(crate) fn camera(&self) -> &CameraState {
        &self.camera
    }

    pub(crate) fn camera_mut(&mut self) -> &mut CameraState {
        &mut self.camera
    }

    pub(crate) fn display_mode(&self) -> DisplayModeEnum {
        self.session_scalars.display_mode
    }

    pub(crate) fn set_display_mode(&mut self, mode: DisplayModeEnum) {
        self.session_scalars.display_mode = mode;
        self.keep_display_mode();
    }

    pub(crate) fn shadows(&self) -> &oblikovati_api::wire::ShadowSettings {
        &self.session_scalars.shadows
    }

    pub(crate) fn set_shadows(&mut self, shadows: oblikovati_api::wire::ShadowSettings) {
        self.session_scalars.shadows = shadows;
    }

    pub(crate) fn camera_projection(&self) -> ProjectionTypeEnum {
        self.session_scalars.camera_projection
    }

    pub(crate) fn set_camera_projection(&mut self, projection: ProjectionTypeEnum) {
        self.session_scalars.camera_projection = projection;
        self.camera.orthographic = projection == ORTHOGRAPHIC_PROJECTION;
    }

    pub(crate) fn camera_for_document(&self, id: DocumentId) -> (CameraState, ProjectionTypeEnum) {
        if self.session_scalars.active_document == Some(id) {
            return (self.camera.clone(), self.session_scalars.camera_projection);
        }
        self.session_scalars
            .document_cameras
            .get(&id)
            .cloned()
            .unwrap_or_else(|| (CameraState::default(), ORTHOGRAPHIC_PROJECTION))
    }

    fn save_active_camera(&mut self) {
        if let Some(active) = self.session_scalars.active_document {
            let entry = (self.camera.clone(), self.session_scalars.camera_projection);
            self.session_scalars.document_cameras.insert(active, entry);
        }
    }

    fn load_camera_for(&mut self, id: DocumentId) {
        let (cam, proj) = self
            .session_scalars
            .document_cameras
            .get(&id)
            .cloned()
            .unwrap_or_else(|| (CameraState::default(), ORTHOGRAPHIC_PROJECTION));
        self.camera = cam;
        self.session_scalars.camera_projection = proj;
        self.set_display_mode(self.document_display_mode(id));
    }

    pub(crate) fn active_document_id(&self) -> Option<DocumentId> {
        self.session_scalars.active_document
    }

    pub(crate) fn documents(&self) -> &BTreeMap<DocumentId, OpenDocument> {
        &self.documents
    }

    pub(crate) fn document(&self, id: DocumentId) -> Option<&OpenDocument> {
        self.documents.get(&id)
    }

    pub(crate) fn document_mut(&mut self, id: DocumentId) -> Option<&mut OpenDocument> {
        self.documents.get_mut(&id)
    }

    pub(crate) fn active_document(&self) -> Option<&OpenDocument> {
        self.session_scalars
            .active_document
            .and_then(|id| self.documents.get(&id))
    }

    pub(crate) fn create_document(
        &mut self,
        kind: DocumentKind,
        display_name: String,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<DocumentId, WorkspaceError> {
        let identity = FileIdentity::new(version, guids)
            .map_err(|e| WorkspaceError::Identity(e.to_string()))?;
        let id = self.allocate_document_id()?;
        let undo = self.preferences.options.undo_depth;
        let session = new_session(id, kind, display_name, identity, undo);
        self.insert_opened_with_camera(id, kind, session, None);
        Ok(id)
    }

    pub(crate) fn set_active_document(&mut self, id: DocumentId) -> Result<(), WorkspaceError> {
        self.require_document(id)?;
        let previous = self.session_scalars.active_document;
        if previous == Some(id) {
            return Ok(());
        }
        self.save_active_camera();
        self.session_scalars.note_active(id);
        self.load_camera_for(id);
        self.sync_catalog_state();
        self.events.publish(DomainEvent::ActiveDocumentChanged {
            previous,
            current: Some(id),
        });
        Ok(())
    }

    pub(crate) fn close_document(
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
        let removed = self.documents.remove(&id).ok_or_else(|| {
            WorkspaceError::NotFound(format!("close document {}: not open", id.raw()))
        })?;
        self.session_scalars.express_documents.remove(&id);
        let kind = removed.kind();
        self.after_document_closed(id, kind);
        Ok(kind)
    }

    pub(crate) fn set_producer_digest_provider(
        &mut self,
        provider: impl FnMut() -> Result<String, String> + 'static,
    ) {
        self.session_scalars.producer_digest_provider = Some(Box::new(provider));
    }

    pub(crate) fn resolve_producer_digest(&mut self) -> Result<String, WorkspaceError> {
        let provider = self
            .session_scalars
            .producer_digest_provider
            .as_mut()
            .ok_or_else(|| {
                WorkspaceError::Invalid(
                    "express open: no verified assembly producer digest provider configured".into(),
                )
            })?;
        provider().map_err(WorkspaceError::Invalid)
    }

    pub(crate) fn is_express_document(&self, id: DocumentId) -> bool {
        self.session_scalars.express_documents.contains(&id)
    }

    pub(crate) fn mark_express(&mut self, id: DocumentId) {
        self.session_scalars.express_documents.insert(id);
    }

    pub(crate) fn clear_express(&mut self, id: DocumentId) {
        self.session_scalars.express_documents.remove(&id);
    }

    pub(crate) fn link_documents(
        &mut self,
        source: DocumentId,
        consumer: DocumentId,
        reference: String,
    ) -> Result<(), WorkspaceError> {
        self.require_document(source)?;
        self.require_document(consumer)?;
        self.dependencies.link(source, consumer, reference);
        Ok(())
    }

    pub(crate) fn select_single(&mut self, item: SelectionItem) {
        self.selection.select_single(item);
        self.tell_selection_change();
    }

    /// Add `item` to the selection, or take it away.
    pub(crate) fn toggle_selection(&mut self, item: SelectionItem) {
        self.selection.toggle(item);
        self.tell_selection_change();
    }

    fn tell_selection_change(&mut self) {
        self.sync_catalog_state();
        let count = self.selection.items().len();
        self.events.publish(DomainEvent::SelectionChanged { count });
    }

    pub(crate) fn clear_selection(&mut self) -> bool {
        if !self.selection.clear() {
            return false;
        }
        self.sync_catalog_state();
        self.events
            .publish(DomainEvent::SelectionChanged { count: 0 });
        true
    }

    pub(crate) fn allocate_document_id(&mut self) -> Result<DocumentId, WorkspaceError> {
        let raw = self.session_scalars.next_document_id;
        self.session_scalars.next_document_id += 1;
        DocumentId::new(raw).map_err(Into::into)
    }

    pub(crate) fn insert_opened_with_camera(
        &mut self,
        id: DocumentId,
        kind: DocumentKind,
        session: OpenDocument,
        initial_camera: Option<(CameraState, ProjectionTypeEnum)>,
    ) {
        self.save_active_camera();
        let previous = self.session_scalars.active_document;
        self.documents.insert(id, session);
        self.session_scalars.note_active(id);
        self.apply_active_camera(id, initial_camera);
        self.sync_catalog_state();
        self.events
            .publish(DomainEvent::DocumentOpened { id, kind });
        self.events.publish(DomainEvent::ActiveDocumentChanged {
            previous,
            current: Some(id),
        });
    }

    fn apply_active_camera(
        &mut self,
        id: DocumentId,
        initial: Option<(CameraState, ProjectionTypeEnum)>,
    ) {
        let (cam, proj) = initial.unwrap_or_else(|| self.new_window_camera());
        self.set_display_mode(self.shell.display_mode_options.new_window_display_mode);
        self.session_scalars
            .document_cameras
            .insert(id, (cam.clone(), proj));
        self.camera = cam;
        self.session_scalars.camera_projection = proj;
    }

    pub(crate) fn finalize_save(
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
        self.host_ext
            .replaced_refs
            .retain(|(owner, _)| *owner != id);
    }

    pub(crate) fn linked_part_snapshot(&self, id: DocumentId) -> Option<Arc<EvaluatedPart>> {
        let source = self.dependencies.primary_source_of(id)?;
        self.dependencies.part_snapshot(source).cloned()
    }

    fn after_document_closed(&mut self, id: DocumentId, kind: DocumentKind) {
        self.dependencies.remove_document(id);
        self.forget_in_place(id);
        self.session_scalars.document_cameras.remove(&id);
        self.session_scalars.document_modes.remove(&id);
        self.shell.stores.document_display_settings.remove(&id);
        self.session_scalars.document_pictures.remove(&id);
        self.shell.stores.document_views.remove(&id);
        self.client_graphics.forget_document(id);
        if self.selection.remove_document(id) {
            self.events.publish(DomainEvent::SelectionChanged {
                count: self.selection.items().len(),
            });
        }
        self.events
            .publish(DomainEvent::DocumentClosed { id, kind });
        if self.session_scalars.active_document == Some(id) {
            self.activate_after_close(id);
        }
        self.session_scalars.activation_order.retain(|it| *it != id);
        self.sync_catalog_state();
    }

    fn activate_after_close(&mut self, closed: DocumentId) {
        let next = self.session_scalars.next_after_close(closed);
        match next {
            Some(next_id) => self.load_camera_for(next_id),
            None => {
                self.camera = CameraState::default();
                self.session_scalars.camera_projection = ORTHOGRAPHIC_PROJECTION;
            }
        }
        self.events.publish(DomainEvent::ActiveDocumentChanged {
            previous: Some(closed),
            current: next,
        });
    }
}

pub(crate) fn save_as_display_name(doc: &OpenDocument, destination: &Path) -> Option<String> {
    let current = doc.display_name();
    let old_stem = doc.path().and_then(|p| p.file_stem()?.to_str());
    if !current.is_empty() && !old_stem.is_some_and(|stem| stem == current) {
        return None;
    }
    let stem = destination.file_stem()?.to_str()?;
    (!stem.is_empty()).then(|| stem.to_owned())
}

pub(crate) fn wrap_new<D: Document>(
    mut doc: D,
    id: FileIdentity,
    undo: usize,
) -> Box<DocumentSession<D>> {
    doc.base_mut().set_guid(id.internal_name);
    Box::new(DocumentSession::new(doc, None, id, undo, false))
}

pub(crate) fn new_session(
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
