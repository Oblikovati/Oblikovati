// SPDX-License-Identifier: GPL-2.0-only
//! Non-generic core state owned by [`crate::Workspace`] so wire routing, lifecycle,
//! selection, preferences, events, and propagation compile once without `<F>` monomorphization.

use crate::{
    events::{DomainEvent, DomainEventBus},
    preferences::WorkspacePreferences,
    project::DesignProject,
    propagation::WorkspaceDependencies,
    selection::{SelectionEngine, SelectionItem},
    session::{DocumentSession, OpenDocument, PresentationDocument},
    shell_state::ShellHostState,
    types::{CameraState, WorkspaceError},
    workspace_catalog::build_command_runtime,
};
use oblikovati_api::types::{
    BASE_ENVIRONMENT, DisplayModeEnum, Environment, ORTHOGRAPHIC_PROJECTION, ProjectionTypeEnum,
    SHADED_WITH_EDGES_RENDERING, UPDATE_CHANNEL_STABLE, UpdateChannel,
};
use oblikovati_assembly::AssemblyDocument;
use oblikovati_command_core::{CatalogState, CommandCatalog, CommandRepl, KeyboardRouter};
use oblikovati_drawing::DrawingDocument;
use oblikovati_foundation::{Document, DocumentId, DocumentKind, FileIdentity, GuidSource};
use oblikovati_part::{EvaluatedPart, PartDocument};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::Arc,
};

pub(crate) type ProducerDigestProvider = Box<dyn FnMut() -> Result<String, String>>;

/// Certification scope achieved by the `#4171` affine + nonlinear drag solver.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CertifiedMoveScope {
    /// Exact rational affine KKT optimum with interval-verified rounded residuals.
    GlobalAffine,
    /// Nonlinear feasible target reached within tolerance.
    ExactFeasibleTarget,
    /// Strict local constrained minimum verified by LICQ, KKT stationarity, and positive reduced Hessian.
    LocalStrictMinimum { min_reduced_eigenvalue: f64 },
}

/// Read-only certified sketch move plan stored between `sketch.planMove` and `sketch.commitMove` (#4171).
#[derive(Clone, Debug)]
pub(crate) struct PendingSketchMovePlan {
    pub(crate) doc_id: DocumentId,
    pub(crate) doc_generation: u64,
    pub(crate) sketch: oblikovati_sketch::DocumentSketchId,
    pub(crate) certified: oblikovati_sketch::Sketch2D,
    pub(crate) changed: bool,
    pub(crate) scope: CertifiedMoveScope,
    pub(crate) max_constraint_residual: f64,
    pub(crate) kkt_residual: f64,
    pub(crate) tolerance: f64,
    pub(crate) parameter_updates: Vec<(String, String)>,
    pub(crate) dimension_changes: Vec<oblikovati_api::wire::SketchMoveDimensionChange>,
    pub(crate) geometric_changes: Vec<oblikovati_api::wire::SketchMoveGeometricChange>,
    pub(crate) requires_dim_approval: bool,
    pub(crate) requires_geom_approval: bool,
}

/// Non-generic core state backing [`crate::Workspace`].
pub(crate) struct WorkspaceState {
    pub(crate) project: DesignProject,
    pub(crate) documents: BTreeMap<DocumentId, OpenDocument>,
    pub(crate) active_document: Option<DocumentId>,
    pub(crate) next_document_id: u64,
    pub(crate) selection: SelectionEngine,
    pub(crate) preferences: WorkspacePreferences,
    pub(crate) repl: CommandRepl,
    pub(crate) router: KeyboardRouter,
    pub(crate) events: DomainEventBus,
    pub(crate) dependencies: WorkspaceDependencies,
    pub(crate) camera: CameraState,
    pub(crate) camera_projection: ProjectionTypeEnum,
    pub(crate) document_cameras: BTreeMap<DocumentId, (CameraState, ProjectionTypeEnum)>,
    pub(crate) display_mode: DisplayModeEnum,
    pub(crate) shadows: oblikovati_api::wire::ShadowSettings,
    pub(crate) active_environment: Environment,
    pub(crate) update_channel: UpdateChannel,
    pub(crate) express_documents: BTreeSet<DocumentId>,
    pub(crate) producer_digest_provider: Option<ProducerDigestProvider>,
    pub(crate) pending_sketch_moves: BTreeMap<String, PendingSketchMovePlan>,
    pub(crate) next_move_token: u64,
    pub(crate) document_sub_types: BTreeMap<DocumentId, String>,
    pub(crate) derived_links: crate::host::DerivedLinksState,
    pub(crate) host_ext: crate::host::HostExtState,
    pub(crate) wire_extensions: crate::wire_extensions::WorkspaceWireExtensions,
    pub(crate) shell: ShellHostState,
    pub(crate) sketch_wire_sessions: BTreeMap<DocumentId, serde_json::Value>,
}

impl WorkspaceState {
    pub(crate) fn new() -> Self {
        let (repl, router) = build_command_runtime();
        let mut state = Self {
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
            camera_projection: ORTHOGRAPHIC_PROJECTION,
            document_cameras: BTreeMap::new(),
            display_mode: SHADED_WITH_EDGES_RENDERING,
            shadows: oblikovati_api::wire::ShadowSettings::default(),
            active_environment: BASE_ENVIRONMENT,
            update_channel: UPDATE_CHANNEL_STABLE,
            express_documents: BTreeSet::new(),
            producer_digest_provider: None,
            pending_sketch_moves: BTreeMap::new(),
            next_move_token: 0,
            document_sub_types: BTreeMap::new(),
            derived_links: crate::host::DerivedLinksState::default(),
            host_ext: crate::host::HostExtState::default(),
            wire_extensions: crate::wire_extensions::WorkspaceWireExtensions::default(),
            shell: ShellHostState::default(),
            sketch_wire_sessions: BTreeMap::new(),
        };
        state.sync_catalog_state();
        state
    }

    pub(crate) fn active_environment(&self) -> Environment {
        self.active_environment
    }
    pub(crate) fn set_active_environment(&mut self, env: Environment) {
        self.active_environment = env;
        self.sync_catalog_state();
    }
    pub(crate) fn sync_catalog_state(&mut self) {
        self.repl.catalog_mut().set_catalog_state(CatalogState {
            has_active_document: self.active_document.is_some(),
            active_environment: self.active_environment,
            has_selection: !self.selection.items().is_empty(),
        });
    }
    pub(crate) fn catalog(&self) -> &CommandCatalog {
        self.repl.catalog()
    }
    pub(crate) fn repl_mut(&mut self) -> &mut CommandRepl {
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
        self.display_mode
    }

    pub(crate) fn set_display_mode(&mut self, mode: DisplayModeEnum) {
        self.display_mode = mode;
    }

    pub(crate) fn shadows(&self) -> &oblikovati_api::wire::ShadowSettings {
        &self.shadows
    }

    pub(crate) fn set_shadows(&mut self, shadows: oblikovati_api::wire::ShadowSettings) {
        self.shadows = shadows;
    }

    pub(crate) fn camera_projection(&self) -> ProjectionTypeEnum {
        self.camera_projection
    }

    pub(crate) fn set_camera_projection(&mut self, projection: ProjectionTypeEnum) {
        self.camera_projection = projection;
        self.camera.orthographic = projection == ORTHOGRAPHIC_PROJECTION;
    }

    pub(crate) fn camera_for_document(&self, id: DocumentId) -> (CameraState, ProjectionTypeEnum) {
        if self.active_document == Some(id) {
            return (self.camera.clone(), self.camera_projection);
        }
        self.document_cameras
            .get(&id)
            .cloned()
            .unwrap_or_else(|| (CameraState::default(), ORTHOGRAPHIC_PROJECTION))
    }

    fn save_active_camera(&mut self) {
        if let Some(active) = self.active_document {
            self.document_cameras
                .insert(active, (self.camera.clone(), self.camera_projection));
        }
    }

    fn load_camera_for(&mut self, id: DocumentId) {
        let (cam, proj) = self
            .document_cameras
            .get(&id)
            .cloned()
            .unwrap_or_else(|| (CameraState::default(), ORTHOGRAPHIC_PROJECTION));
        self.camera = cam;
        self.camera_projection = proj;
    }

    pub(crate) fn active_document_id(&self) -> Option<DocumentId> {
        self.active_document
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
        self.active_document.and_then(|id| self.documents.get(&id))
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
        let previous = self.active_document;
        if previous == Some(id) {
            return Ok(());
        }
        self.save_active_camera();
        self.active_document = Some(id);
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
        self.express_documents.remove(&id);
        let kind = removed.kind();
        self.after_document_closed(id, kind);
        Ok(kind)
    }

    pub(crate) fn set_producer_digest_provider(
        &mut self,
        provider: impl FnMut() -> Result<String, String> + 'static,
    ) {
        self.producer_digest_provider = Some(Box::new(provider));
    }

    pub(crate) fn resolve_producer_digest(&mut self) -> Result<String, WorkspaceError> {
        let provider = self.producer_digest_provider.as_mut().ok_or_else(|| {
            WorkspaceError::Invalid(
                "express open: no verified assembly producer digest provider configured".into(),
            )
        })?;
        provider().map_err(WorkspaceError::Invalid)
    }

    pub(crate) fn is_express_document(&self, id: DocumentId) -> bool {
        self.express_documents.contains(&id)
    }

    pub(crate) fn mark_express(&mut self, id: DocumentId) {
        self.express_documents.insert(id);
    }

    pub(crate) fn clear_express(&mut self, id: DocumentId) {
        self.express_documents.remove(&id);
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

    pub(crate) fn select_single(&mut self, item: SelectionItem) -> bool {
        let accepted = self.selection.select_single(item);
        if accepted {
            self.sync_catalog_state();
            self.events.publish(DomainEvent::SelectionChanged {
                count: self.selection.items().len(),
            });
        }
        accepted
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
        let raw = self.next_document_id;
        self.next_document_id += 1;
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
        let previous = self.active_document;
        self.documents.insert(id, session);
        self.active_document = Some(id);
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
        let (cam, proj) =
            initial.unwrap_or_else(|| (CameraState::default(), ORTHOGRAPHIC_PROJECTION));
        self.document_cameras.insert(id, (cam.clone(), proj));
        self.camera = cam;
        self.camera_projection = proj;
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
    }

    pub(crate) fn linked_part_snapshot(&self, id: DocumentId) -> Option<Arc<EvaluatedPart>> {
        let source = self.dependencies.primary_source_of(id)?;
        self.dependencies.part_snapshot(source).cloned()
    }

    fn after_document_closed(&mut self, id: DocumentId, kind: DocumentKind) {
        self.dependencies.remove_document(id);
        self.document_cameras.remove(&id);
        if self.selection.remove_document(id) {
            self.events.publish(DomainEvent::SelectionChanged {
                count: self.selection.items().len(),
            });
        }
        self.events
            .publish(DomainEvent::DocumentClosed { id, kind });
        if self.active_document == Some(id) {
            self.activate_after_close(id);
        }
        self.sync_catalog_state();
    }

    fn activate_after_close(&mut self, closed: DocumentId) {
        let next = self.documents.keys().next_back().copied();
        self.active_document = next;
        match next {
            Some(next_id) => self.load_camera_for(next_id),
            None => {
                self.camera = CameraState::default();
                self.camera_projection = ORTHOGRAPHIC_PROJECTION;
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
