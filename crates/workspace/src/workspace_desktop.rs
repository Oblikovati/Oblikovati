// SPDX-License-Identifier: GPL-2.0-only
//! Desktop presentation, unified feature-edit tool launch, keyboard routing, and project loading
//! helpers exposed on [`Workspace`] so `oblikovati-head` renders and edits documents without
//! importing domain crates directly.

#[path = "workspace_desktop_helpers.rs"]
mod helpers;

use crate::sketch_pictures::SketchPictureStore;
use crate::workspace_face_mesh::{ResultNotes, WorkspaceBrowserItem, WorkspaceFaceMesh};
use crate::{
    types::{CameraState, WorkspaceError},
    workspace::Workspace,
    workspace_catalog::start_slice_tool,
    workspace_sketch_annotations::with_shown_sketch,
    workspace_state::WorkspaceState,
};
use helpers::non_part_browser_items;
pub(crate) use helpers::{collect_part_browser_items, collect_part_face_meshes};
use oblikovati_api::{
    types::{DisplayModeEnum, Environment},
    wire::{CommandInfo, CommandLineResult, SearchCommandsArgs, SubmitCommandLineArgs},
};
use oblikovati_assembly::AssemblyDocument;
use oblikovati_command_core::{
    BindableOperation, CommandDescriptor, InteractiveTool, KeyInputEvent, RouteDecision,
    RouterContext, SketchOverlaySampler, ToolLaunchMode,
};
use oblikovati_foundation::{DocumentId, DocumentKind, FeatureId};
use oblikovati_part::{PartFeatureSlice, ShownLocator};
use oblikovati_storage::DocumentFiles;
use std::sync::Arc;

type SketchStrokes = Option<Arc<dyn SketchOverlaySampler>>;
type DisplaySnapshotPayload = (
    Vec<WorkspaceFaceMesh>,
    SketchStrokes,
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
    /// The other components of the assembly around a component that is edited in place.
    pub surroundings: Vec<[[f64; 3]; 3]>,
    /// The visible 2D and 3D sketches; the viewport samples them for its zoom.
    pub sketches: Option<Arc<dyn SketchOverlaySampler>>,
    pub browser_features: Vec<WorkspaceBrowserItem>,
    pub camera: CameraState,
    pub display_mode: DisplayModeEnum,
    /// What the user must know of the feature that a preview shows.
    pub result_notes: ResultNotes,
    /// What a preview draws beside its feature. Nothing keeps it after the preview.
    pub result_display: Option<ShownLocator>,
}

impl<F: DocumentFiles> Workspace<F> {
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
        self.leave_corner_tool();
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
        if let Some(document) = self.active_document_id() {
            self.read_linked_pictures(document)?;
        }
        self.state.active_display_snapshot()
    }

    /// What the window `id` shows, with its own camera, also while another window is in front.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.window_display_snapshot(7).is_err());
    /// ```
    pub fn window_display_snapshot(
        &mut self,
        id: u64,
    ) -> Result<WorkspaceDisplaySnapshot, WorkspaceError> {
        let (camera, display_mode, _) = self.window_view(id)?;
        let (document, _) = self.state.window_place(id)?;
        let kind = self.state.require_document(document)?.kind();
        self.read_linked_pictures(document)?;
        let payload = self.state.display_data_for_kind(document, kind)?;
        let mut shown = self.state.display_snapshot_with(document, payload)?;
        if self.active_document_id() != Some(document) {
            // Only the document that the user edits in place has components around it.
            shown.surroundings.clear();
        }
        shown.camera = camera;
        shown.display_mode = display_mode;
        Ok(shown)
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

    /// The editor window of a command that changes the complete part.
    pub(crate) fn part_editor(
        &mut self,
        command: &str,
    ) -> Result<Box<dyn InteractiveTool>, WorkspaceError> {
        let id = self.active_document_id().ok_or_else(|| {
            WorkspaceError::Invalid(format!("{command}: expected an active part"))
        })?;
        self.require_part(id)?;
        let evaluated = self.evaluate_part(id)?;
        let part = self.require_part(id)?.document();
        Ok(part.editor(command, &evaluated)?)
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
        match self.expand_alias(&args.line) {
            Ok(line) => self.repl.submit(&SubmitCommandLineArgs { line }),
            Err(reason) => self.repl.refuse(&args.line, &reason),
        }
    }

    fn active_part_parameters(&self) -> Option<oblikovati_parameters::ParameterSheet> {
        let id = self.session_scalars.active_document?;
        self.sketch_parameters(id).cloned()
    }

    pub(crate) fn active_display_snapshot(
        &mut self,
    ) -> Result<Option<WorkspaceDisplaySnapshot>, WorkspaceError> {
        let Some(id) = self.session_scalars.active_document else {
            return Ok(None);
        };
        let kind = self.require_document(id)?.kind();
        let payload = self.display_data_for_kind(id, kind)?;
        self.display_snapshot_with(id, payload).map(Some)
    }

    fn display_snapshot_with(
        &mut self,
        id: DocumentId,
        payload: DisplaySnapshotPayload,
    ) -> Result<WorkspaceDisplaySnapshot, WorkspaceError> {
        let doc = self.require_document(id)?;
        let meta = (
            id,
            doc.kind(),
            doc.display_name().to_owned(),
            doc.generation(),
        );
        let surroundings = self.in_place_surroundings(self.display_detail())?;
        let view = (surroundings, self.camera().clone(), self.display_mode());
        Ok(build_display_snapshot(meta, payload, view))
    }

    /// The picture of an open assembly with the content of `copy`; the assembly does not change.
    pub(crate) fn display_of_assembly_copy(
        &mut self,
        id: DocumentId,
        copy: &AssemblyDocument,
    ) -> Result<WorkspaceDisplaySnapshot, WorkspaceError> {
        let evaluated = self.dependencies.evaluate_assembly_copy(id, copy)?;
        let faces = self.component_meshes(id, &evaluated, self.display_detail())?;
        let browser = non_part_browser_items(self.documents.get(&id));
        let sketches = self.assembly_sketches(id)?;
        self.display_snapshot_with(id, (faces, sketches, browser))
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
        let mut pictures = std::mem::take(&mut self.aux.sketch_pictures);
        let shown = self.part_display_with(id, &mut pictures);
        self.aux.sketch_pictures = pictures;
        shown
    }

    fn part_display_with(
        &mut self,
        id: DocumentId,
        pictures: &mut SketchPictureStore,
    ) -> Result<DisplaySnapshotPayload, WorkspaceError> {
        let evaluated = self.evaluate_part(id)?;
        let part = self.require_part(id)?.document();
        let prefs = self.preferences();
        let assets = Some((&prefs.project_assets, &prefs.builtin_assets));
        let (model, detail) = ((part, &*evaluated), self.display_detail());
        let faces = helpers::collect_part_face_meshes_with_assets(model, assets, detail)?;
        let file_name = display_file_name(self.require_document(id)?);
        let shown = with_shown_sketch(part, self.sketch_view(id))?;
        let strokes = evaluated.sketch_overlay_sampler(&shown, &file_name);
        let sketches = pictures.with_sketch_images((&evaluated, &shown), strokes);
        let browser = collect_part_browser_items(part, &evaluated);
        Ok((faces, Some(sketches), browser))
    }

    pub(crate) fn assembly_display_data(
        &mut self,
        id: DocumentId,
    ) -> Result<DisplaySnapshotPayload, WorkspaceError> {
        let evaluated = self.evaluate_assembly(id)?;
        let faces = self.component_meshes(id, &evaluated, self.display_detail())?;
        let browser = non_part_browser_items(self.documents.get(&id));
        Ok((faces, self.assembly_sketches(id)?, browser))
    }

    /// The strokes of the sketches that belong to the assembly itself (#4428).
    fn assembly_sketches(&mut self, id: DocumentId) -> Result<SketchStrokes, WorkspaceError> {
        let sketches = self.sketches_of(id);
        if sketches.is_none_or(|sketches| sketches.sketches().is_empty()) {
            return Ok(None);
        }
        let name = self.require_document(id)?.display_name().to_owned();
        let view = self.sketch_view(id);
        self.read_sketch_owner(id, |evaluated, part| {
            let shown = with_shown_sketch(part, view)?;
            Ok(Some(evaluated.sketch_overlay_sampler(&shown, &name)))
        })
    }
}

fn display_file_name(open: &crate::session::OpenDocument) -> String {
    open.path()
        .and_then(std::path::Path::file_name)
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| open.display_name().to_owned())
}

fn build_display_snapshot(
    (document_id, document_kind, title, generation): (DocumentId, DocumentKind, String, u64),
    (faces, sketches, browser_features): DisplaySnapshotPayload,
    (surroundings, camera, display_mode): (Vec<[[f64; 3]; 3]>, CameraState, DisplayModeEnum),
) -> WorkspaceDisplaySnapshot {
    WorkspaceDisplaySnapshot {
        document_id,
        document_kind,
        title,
        generation,
        faces,
        surroundings,
        sketches,
        browser_features,
        camera,
        display_mode,
        result_notes: ResultNotes::default(),
        result_display: None,
    }
}
