// SPDX-License-Identifier: GPL-2.0-only
//! Desktop presentation, unified feature-edit tool launch, keyboard routing, and project loading
//! helpers exposed on [`Workspace`] so `oblikovati-head` renders and edits documents without
//! importing domain crates directly.

#[path = "workspace_desktop_helpers.rs"]
mod helpers;

use crate::{
    session::OpenDocument,
    types::{CameraState, WorkspaceError},
    workspace::Workspace,
    workspace_catalog::start_slice_tool,
    workspace_state::WorkspaceState,
};
pub(crate) use helpers::display_mesh_options;
use helpers::{
    collect_part_browser_items, collect_part_face_meshes, non_part_browser_items,
    parse_project_bytes, wrap_assembly_triangles,
};
use oblikovati_api::{
    types::{DisplayModeEnum, Environment},
    wire::{CommandInfo, CommandLineResult, SearchCommandsArgs, SubmitCommandLineArgs},
};
use oblikovati_command_core::{
    BindableOperation, CommandDescriptor, InteractiveTool, KeyInputEvent, KeyboardRouter,
    RouteDecision, RouterContext, SketchOverlaySampler, ToolLaunchMode,
};
use oblikovati_foundation::{DocumentId, DocumentKind, FeatureId};
use oblikovati_part::PartFeatureSlice;
use oblikovati_storage::DocumentFiles;
use std::{path::Path, sync::Arc};

/// Plain tessellated face mesh emitted by [`Workspace::active_display_snapshot`] for viewport upload.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceFaceMesh {
    pub feature_id: FeatureId,
    pub face_key: Vec<u8>,
    pub triangles: Vec<[[f64; 3]; 3]>,
    pub normals: Vec<[[f64; 3]; 3]>,
}

/// Plain Model Browser outline entry emitted by [`Workspace::active_display_snapshot`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceBrowserItem {
    pub id: FeatureId,
    pub name: String,
    pub kind: &'static str,
    pub editable: bool,
    pub suppressed: bool,
    pub healthy: bool,
    pub health_summary: String,
}

type DisplaySnapshotPayload = (
    Vec<WorkspaceFaceMesh>,
    Option<Arc<dyn SketchOverlaySampler>>,
    Vec<WorkspaceBrowserItem>,
);

/// Plain display and Model Browser snapshot for the active document (zero Martensite handles).
#[derive(Clone, Debug)]
pub struct WorkspaceDisplaySnapshot {
    pub document_id: DocumentId,
    pub document_kind: DocumentKind,
    pub title: String,
    pub generation: u64,
    pub faces: Vec<WorkspaceFaceMesh>,
    /// The visible 2D and 3D sketches; the viewport samples them for its zoom.
    pub sketches: Option<Arc<dyn SketchOverlaySampler>>,
    pub browser_features: Vec<WorkspaceBrowserItem>,
    pub camera: CameraState,
    pub display_mode: DisplayModeEnum,
}

impl<F: DocumentFiles> Workspace<F> {
    /// Mutable access to the authoritative [`KeyboardRouter`] (e.g. for Keyboard Customize rebinding).
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.router_mut();
    /// ```
    pub fn router_mut(&mut self) -> &mut KeyboardRouter {
        &mut self.state.router
    }

    /// Return the live authoring environment (e.g. Base vs Sketch) synced to `CommandCatalog`.
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.active_environment();
    /// ```
    pub fn active_environment(&self) -> Environment {
        self.state.active_environment()
    }

    /// Update the live authoring environment and synchronize `CommandCatalog::set_catalog_state`.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// ws.set_active_environment(oblikovati_api::types::BASE_ENVIRONMENT);
    /// ```
    pub fn set_active_environment(&mut self, env: Environment) {
        self.state.set_active_environment(env);
    }

    /// Route one raw keyboard event through the workspace's 5-level [`KeyboardRouter`].
    ///
    /// # Example
    /// ```no_run
    /// fn route(ws: &oblikovati_workspace::Workspace<oblikovati_workspace::MemoryDocumentFiles>, ev: &oblikovati_command_core::KeyInputEvent, ctx: &oblikovati_command_core::RouterContext) {
    ///     let _ = ws.route_key(ev, ctx);
    /// }
    /// ```
    pub fn route_key(&self, event: &KeyInputEvent, ctx: &RouterContext) -> RouteDecision {
        self.state.router.route(event, ctx)
    }

    /// Forward `Escape` to the workspace's [`oblikovati_command_core::CommandRepl`].
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.escape_command_line();
    /// ```
    pub fn escape_command_line(&mut self) -> CommandLineResult {
        let ended = self.state.repl.escape();
        self.commit_finished_tool(ended)
    }

    /// Search the authoritative [`oblikovati_command_core::CommandCatalog`] using the same logic as `ui.search`.
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.search_commands("extrude");
    /// ```
    pub fn search_commands(&self, query: &str) -> Vec<CommandInfo> {
        let res = self.state.catalog().search(&SearchCommandsArgs {
            query: query.to_owned(),
        });
        res.commands.unwrap_or_default()
    }

    /// Snapshot all registered [`CommandDescriptor`] entries from [`oblikovati_command_core::CommandCatalog`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(!ws.catalog_descriptors().is_empty());
    /// ```
    pub fn catalog_descriptors(&self) -> Vec<CommandDescriptor> {
        self.state
            .catalog()
            .descriptors()
            .into_iter()
            .cloned()
            .collect()
    }

    /// Snapshot all registered [`BindableOperation`] entries from [`KeyboardRouter`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(!ws.bindable_operations().is_empty());
    /// ```
    pub fn bindable_operations(&self) -> Vec<BindableOperation> {
        self.state
            .router
            .search_operations("")
            .into_iter()
            .cloned()
            .collect()
    }

    /// Open a hydrated [`InteractiveTool`] (`PropertyPanelSpec`) to edit `feature_id` in `doc_id`.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.edit_feature_tool(oblikovati_foundation::DocumentId::new(1).unwrap(), oblikovati_foundation::FeatureId::new(1).unwrap());
    /// ```
    pub fn edit_feature_tool(
        &self,
        doc_id: DocumentId,
        feature_id: FeatureId,
    ) -> Result<Box<dyn InteractiveTool>, WorkspaceError> {
        self.state.edit_feature_tool(doc_id, feature_id)
    }

    /// Start a live [`InteractiveTool`] for `command_id` across Part, Datum, Sketch, Assembly, and Drawing slices.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.start_command_tool("Part.Extrude", oblikovati_command_core::ToolLaunchMode::Create);
    /// ```
    pub fn start_command_tool(
        &self,
        command_id: &str,
        mode: ToolLaunchMode,
    ) -> Result<Box<dyn InteractiveTool>, WorkspaceError> {
        self.state.start_command_tool(command_id, mode)
    }

    /// Evaluate the active document (when needed) and build a plain display + Model Browser snapshot.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.active_display_snapshot();
    /// ```
    pub fn active_display_snapshot(
        &mut self,
    ) -> Result<Option<WorkspaceDisplaySnapshot>, WorkspaceError> {
        self.state.active_display_snapshot()
    }

    /// Load a `.opj` design project file from `self.files` and make it active on the workspace.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.load_project_file(std::path::Path::new("project.opj"));
    /// ```
    pub fn load_project_file(&mut self, path: &Path) -> Result<(), WorkspaceError> {
        let canonical = self
            .files_mut()
            .canonical_path(path)
            .map_err(|e| WorkspaceError::Io(e.to_string()))?;
        let bytes = self
            .files_mut()
            .read(&canonical)
            .map_err(|e| WorkspaceError::Io(e.to_string()))?;
        let mut project = parse_project_bytes(&canonical, &bytes)?;
        if project.root().is_none()
            && let Some(parent) = canonical.parent()
        {
            project.set_root(parent.to_path_buf());
        }
        self.state.project = project;
        Ok(())
    }

    /// Create or activate `state_name` on the active Part document and optionally suppress its latest feature.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.apply_model_state_table("Primary", false);
    /// ```
    pub fn apply_model_state_table(
        &mut self,
        state_name: &str,
        suppress_selected: bool,
    ) -> Result<u64, WorkspaceError> {
        let doc_id = self.active_document_id().ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "model state {state_name:?} (no active document): expected an open Part document"
            ))
        })?;
        let (member_id, _) = self.edit_part(doc_id, "Model State Table", |doc| {
            mutate_part_model_state(doc, state_name, suppress_selected)
        })?;
        Ok(member_id)
    }
}

fn mutate_part_model_state(
    doc: &mut oblikovati_part::PartDocument,
    state_name: &str,
    suppress_selected: bool,
) -> Result<u64, oblikovati_foundation::DomainError> {
    let target = state_name.trim();
    let name = if target.is_empty() { "Primary" } else { target };
    let member_id = match doc.model_states().list().iter().find(|m| m.name == name) {
        Some(existing) => existing.id,
        None => doc.add_model_state(name)?,
    };
    doc.set_active_model_state(member_id)?;
    if let Some(last_id) = doc.features().features().last().map(|f| f.id()) {
        doc.set_suppressed(last_id, suppress_selected)?;
    }
    Ok(member_id)
}

impl WorkspaceState {
    pub(crate) fn edit_feature_tool(
        &self,
        doc_id: DocumentId,
        feature_id: FeatureId,
    ) -> Result<Box<dyn InteractiveTool>, WorkspaceError> {
        let doc = self.require_document(doc_id)?;
        let part = doc.as_part().ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "edit feature {}: document {} is not a Part",
                feature_id.raw(),
                doc_id.raw()
            ))
        })?;
        PartFeatureSlice::edit_tool(part.document(), feature_id).map_err(Into::into)
    }

    pub(crate) fn start_command_tool(
        &self,
        command_id: &str,
        mode: ToolLaunchMode,
    ) -> Result<Box<dyn InteractiveTool>, WorkspaceError> {
        if let Some(tool) = self.try_edit_active_part(mode) {
            return Ok(tool);
        }
        let resolved_id =
            crate::workspace_sketch3d_commit::resolve_enabled_command_id(self, command_id)?;
        start_slice_tool(&resolved_id, mode, self.active_part_parameters()).ok_or_else(|| {
            WorkspaceError::NotFound(format!("interactive tool for command {command_id:?}"))
        })
    }

    fn try_edit_active_part(&self, mode: ToolLaunchMode) -> Option<Box<dyn InteractiveTool>> {
        let ToolLaunchMode::Edit { target_id } = mode else {
            return None;
        };
        let active_id = self.session_scalars.active_document?;
        if !self
            .documents
            .get(&active_id)
            .is_some_and(|doc| doc.kind() == DocumentKind::Part)
        {
            return None;
        }
        self.edit_feature_tool(active_id, target_id).ok()
    }

    pub(crate) fn refresh_part_tool_factories(&mut self) {
        if self.repl.active_tool().is_none() {
            let params = self.active_part_parameters().unwrap_or_else(|| {
                oblikovati_parameters::ParameterSheet::new(
                    oblikovati_foundation::UnitsOfMeasure::default(),
                )
            });
            PartFeatureSlice::register_tool_factories_with_parameters(&mut self.repl, move || {
                params.clone()
            });
        }
    }

    pub(crate) fn submit_repl(&mut self, args: &SubmitCommandLineArgs) -> CommandLineResult {
        if self.repl.active_tool().is_none() {
            self.refresh_part_tool_factories();
        }
        self.repl.submit(args)
    }

    fn active_part_parameters(&self) -> Option<oblikovati_parameters::ParameterSheet> {
        self.session_scalars
            .active_document
            .and_then(|id| self.documents.get(&id))
            .and_then(OpenDocument::as_part)
            .map(|part| part.document().parameters().clone())
    }

    pub(crate) fn active_display_snapshot(
        &mut self,
    ) -> Result<Option<WorkspaceDisplaySnapshot>, WorkspaceError> {
        let Some(id) = self.session_scalars.active_document else {
            return Ok(None);
        };
        let (kind, title, generation) = {
            let doc = self.require_document(id)?;
            (doc.kind(), doc.display_name().to_owned(), doc.generation())
        };
        let (faces, sketches, browser_features) = self.display_data_for_kind(id, kind)?;
        Ok(Some(WorkspaceDisplaySnapshot {
            document_id: id,
            document_kind: kind,
            title,
            generation,
            faces,
            sketches,
            browser_features,
            camera: self.camera().clone(),
            display_mode: self.display_mode(),
        }))
    }

    fn display_data_for_kind(
        &mut self,
        id: DocumentId,
        kind: DocumentKind,
    ) -> Result<DisplaySnapshotPayload, WorkspaceError> {
        match kind {
            DocumentKind::Part => self.part_display_data(id),
            DocumentKind::Assembly => self.assembly_display_data(id),
            DocumentKind::Drawing | DocumentKind::Presentation => {
                let items = non_part_browser_items(self.documents.get(&id));
                Ok((Vec::new(), None, items))
            }
        }
    }

    fn part_display_data(
        &mut self,
        id: DocumentId,
    ) -> Result<DisplaySnapshotPayload, WorkspaceError> {
        let evaluated = self.evaluate_part(id)?;
        let open = self.require_document(id)?;
        let part = open.as_part().ok_or_else(|| {
            WorkspaceError::Invalid(format!("document {}: expected a Part", id.raw()))
        })?;
        let part = part.document();
        let faces = collect_part_face_meshes(part, &evaluated)?;
        let saved_name = open.path().and_then(std::path::Path::file_name);
        let file_name = saved_name.map(|name| name.to_string_lossy().into_owned());
        let file_name = file_name.unwrap_or_else(|| open.display_name().to_owned());
        let sketches = evaluated.sketch_overlay_sampler(part, &file_name);
        let browser = collect_part_browser_items(part, &evaluated);
        Ok((faces, Some(sketches), browser))
    }

    fn assembly_display_data(
        &mut self,
        id: DocumentId,
    ) -> Result<DisplaySnapshotPayload, WorkspaceError> {
        self.ensure_linked_parts_evaluated(id)?;
        let evaluated = self.evaluate_assembly(id)?;
        let triangles = evaluated.world_display_triangles(display_mesh_options())?;
        let faces = wrap_assembly_triangles(triangles);
        let browser = non_part_browser_items(self.documents.get(&id));
        Ok((faces, None, browser))
    }

    fn ensure_linked_parts_evaluated(
        &mut self,
        consumer: DocumentId,
    ) -> Result<(), WorkspaceError> {
        let mut visited = std::collections::BTreeSet::from([consumer]);
        for src in self.direct_sources(consumer) {
            self.ensure_component_evaluated_rec(src, &mut visited)?;
        }
        Ok(())
    }

    pub(crate) fn ensure_component_evaluated(
        &mut self,
        id: DocumentId,
    ) -> Result<(), WorkspaceError> {
        let mut visited = std::collections::BTreeSet::new();
        self.ensure_component_evaluated_rec(id, &mut visited)
    }

    fn ensure_component_evaluated_rec(
        &mut self,
        id: DocumentId,
        visited: &mut std::collections::BTreeSet<DocumentId>,
    ) -> Result<(), WorkspaceError> {
        if !visited.insert(id) {
            return Ok(());
        }
        match self.documents.get(&id).map(OpenDocument::kind) {
            Some(DocumentKind::Part) => self.eval_part_if_missing(id),
            Some(DocumentKind::Assembly) => self.eval_sub_assembly_if_missing(id, visited),
            _ => Ok(()),
        }
    }

    fn eval_part_if_missing(&mut self, id: DocumentId) -> Result<(), WorkspaceError> {
        if self.dependencies.part_snapshot(id).is_none() {
            let _ = self.evaluate_part(id)?;
        }
        Ok(())
    }

    fn eval_sub_assembly_if_missing(
        &mut self,
        id: DocumentId,
        visited: &mut std::collections::BTreeSet<DocumentId>,
    ) -> Result<(), WorkspaceError> {
        for src in self.direct_sources(id) {
            self.ensure_component_evaluated_rec(src, visited)?;
        }
        if self.dependencies.assembly_snapshot(id).is_none() {
            let _ = self.evaluate_assembly(id)?;
        }
        Ok(())
    }

    fn direct_sources(&self, consumer: DocumentId) -> Vec<DocumentId> {
        self.dependencies
            .edges()
            .into_iter()
            .filter(|e| e.consumer == consumer)
            .map(|e| e.source)
            .collect()
    }
}
