// SPDX-License-Identifier: GPL-2.0-only
//! Desktop presentation, unified feature-edit tool launch, keyboard routing, and project loading
//! helpers exposed on [`Workspace`] so `oblikovati-head` renders and edits documents without
//! importing domain crates directly.

use crate::{
    project::DesignProject,
    session::OpenDocument,
    types::{CameraState, WorkspaceError},
    workspace::Workspace,
    workspace_catalog::start_slice_tool,
    workspace_state::WorkspaceState,
};
use oblikovati_api::{
    types::DisplayModeEnum,
    wire::{CommandInfo, CommandLineResult, SearchCommandsArgs, SubmitCommandLineArgs},
};
use oblikovati_command_core::{
    BindableOperation, CommandDescriptor, InteractiveTool, KeyInputEvent, KeyboardRouter,
    RouteDecision, RouterContext, ToolLaunchMode,
};
use oblikovati_foundation::{DocumentId, DocumentKind, FeatureId};
use oblikovati_part::{
    EvaluatedPart, FeatureEvaluationStatus, PartDocument, PartFeatureKind, PartFeatureSlice,
    PrismMeshOptions,
};
use oblikovati_storage::DocumentFiles;
use std::path::Path;

const DISPLAY_CHORD_ERROR: f64 = 0.05; // tol:tessellation display linear chord deflection
const DISPLAY_ANGULAR_ERROR: f64 = 0.25; // tol:tessellation display angular deflection in radians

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
    pub kind: String,
    pub suppressed: bool,
    pub healthy: bool,
    pub health_summary: String,
}

/// Plain display and Model Browser snapshot for the active document (zero Martensite handles).
#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceDisplaySnapshot {
    pub document_id: DocumentId,
    pub document_kind: DocumentKind,
    pub title: String,
    pub generation: u64,
    pub faces: Vec<WorkspaceFaceMesh>,
    pub browser_features: Vec<WorkspaceBrowserItem>,
    pub camera: CameraState,
    pub display_mode: DisplayModeEnum,
}

impl<F: DocumentFiles> Workspace<F> {
    /// Mutable access to the authoritative [`KeyboardRouter`] (e.g. for Keyboard Customize rebinding).
    pub fn router_mut(&mut self) -> &mut KeyboardRouter {
        &mut self.state.router
    }

    /// Route one raw keyboard event through the workspace's 5-level [`KeyboardRouter`].
    pub fn route_key(&self, event: &KeyInputEvent, ctx: &RouterContext) -> RouteDecision {
        self.state.router.route(event, ctx)
    }

    /// Submit one command line into the workspace's unified [`oblikovati_command_core::CommandRepl`].
    pub fn submit_command_line(&mut self, line: &str) -> CommandLineResult {
        self.state.repl.submit(&SubmitCommandLineArgs {
            line: line.to_owned(),
        })
    }

    /// Forward `Escape` to the workspace's [`oblikovati_command_core::CommandRepl`].
    pub fn escape_command_line(&mut self) -> CommandLineResult {
        self.state.repl.escape()
    }

    /// Search the authoritative [`oblikovati_command_core::CommandCatalog`] using the same logic as `ui.search`.
    pub fn search_commands(&self, query: &str) -> Vec<CommandInfo> {
        let res = self.state.catalog().search(&SearchCommandsArgs {
            query: query.to_owned(),
        });
        res.commands.unwrap_or_default()
    }

    /// Snapshot all registered [`CommandDescriptor`] entries from [`oblikovati_command_core::CommandCatalog`].
    pub fn catalog_descriptors(&self) -> Vec<CommandDescriptor> {
        self.state
            .catalog()
            .descriptors()
            .into_iter()
            .cloned()
            .collect()
    }

    /// Snapshot all registered [`BindableOperation`] entries from [`KeyboardRouter`].
    pub fn bindable_operations(&self) -> Vec<BindableOperation> {
        self.state
            .router
            .search_operations("")
            .into_iter()
            .cloned()
            .collect()
    }

    /// Open a hydrated [`InteractiveTool`] (`PropertyPanelSpec`) to edit `feature_id` in `doc_id`.
    /// Shared by both Model Browser right-click `"Edit Feature"` and double-click dispatch.
    pub fn edit_feature_tool(
        &self,
        doc_id: DocumentId,
        feature_id: FeatureId,
    ) -> Result<Box<dyn InteractiveTool>, WorkspaceError> {
        self.state.edit_feature_tool(doc_id, feature_id)
    }

    /// Start a live [`InteractiveTool`] for `command_id` across Part, Datum, Sketch, Assembly, and Drawing slices.
    pub fn start_command_tool(
        &self,
        command_id: &str,
        mode: ToolLaunchMode,
    ) -> Result<Box<dyn InteractiveTool>, WorkspaceError> {
        self.state.start_command_tool(command_id, mode)
    }

    /// Evaluate the active document (when needed) and build a plain display + Model Browser snapshot.
    pub fn active_display_snapshot(
        &mut self,
    ) -> Result<Option<WorkspaceDisplaySnapshot>, WorkspaceError> {
        self.state.active_display_snapshot()
    }

    /// Load a `.opj` design project file from `self.files` and make it active on the workspace.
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
        if let ToolLaunchMode::Edit { target_id } = mode
            && let Some(active_id) = self.active_document
            && self
                .documents
                .get(&active_id)
                .is_some_and(|doc| doc.kind() == DocumentKind::Part)
            && let Ok(tool) = self.edit_feature_tool(active_id, target_id)
        {
            return Ok(tool);
        }
        let resolved_id = self
            .catalog()
            .resolve_id_or_alias(command_id)
            .map(|desc| desc.id.clone())
            .unwrap_or_else(|| command_id.to_owned());
        start_slice_tool(&resolved_id, mode).ok_or_else(|| {
            WorkspaceError::NotFound(format!("interactive tool for command {command_id:?}"))
        })
    }

    pub(crate) fn active_display_snapshot(
        &mut self,
    ) -> Result<Option<WorkspaceDisplaySnapshot>, WorkspaceError> {
        let Some(id) = self.active_document else {
            return Ok(None);
        };
        let (kind, title, generation) = {
            let doc = self.require_document(id)?;
            (doc.kind(), doc.display_name().to_owned(), doc.generation())
        };
        let (faces, browser_features) = match kind {
            DocumentKind::Part => self.part_display_data(id)?,
            DocumentKind::Assembly | DocumentKind::Drawing | DocumentKind::Presentation => {
                (Vec::new(), self.non_part_browser_items(id))
            }
        };
        Ok(Some(WorkspaceDisplaySnapshot {
            document_id: id,
            document_kind: kind,
            title,
            generation,
            faces,
            browser_features,
            camera: self.camera.clone(),
            display_mode: self.display_mode,
        }))
    }

    fn part_display_data(
        &mut self,
        id: DocumentId,
    ) -> Result<(Vec<WorkspaceFaceMesh>, Vec<WorkspaceBrowserItem>), WorkspaceError> {
        let evaluated = self.evaluate_part(id)?;
        let part = self
            .require_document(id)?
            .as_part()
            .expect("part kind already verified")
            .document();
        let faces = collect_part_face_meshes(&evaluated)?;
        let browser = collect_part_browser_items(part, &evaluated);
        Ok((faces, browser))
    }

    fn non_part_browser_items(&self, id: DocumentId) -> Vec<WorkspaceBrowserItem> {
        let Some(doc) = self.documents.get(&id) else {
            return Vec::new();
        };
        match doc {
            OpenDocument::Assembly(session) => session
                .document()
                .occurrences()
                .iter()
                .enumerate()
                .filter_map(|(idx, occ)| {
                    let fid = FeatureId::new((idx + 1) as u64).ok()?;
                    Some(WorkspaceBrowserItem {
                        id: fid,
                        name: occ.name.clone(),
                        kind: "Occurrence".into(),
                        suppressed: occ.suppressed,
                        healthy: true,
                        health_summary: String::new(),
                    })
                })
                .collect(),
            OpenDocument::Drawing(session) => session
                .document()
                .sheets()
                .iter()
                .enumerate()
                .filter_map(|(idx, sheet)| {
                    let fid = FeatureId::new((idx + 1) as u64).ok()?;
                    Some(WorkspaceBrowserItem {
                        id: fid,
                        name: sheet.name.clone(),
                        kind: "Sheet".into(),
                        suppressed: false,
                        healthy: true,
                        health_summary: String::new(),
                    })
                })
                .collect(),
            OpenDocument::Part(_) | OpenDocument::Presentation(_) => Vec::new(),
        }
    }
}

fn collect_part_face_meshes(
    evaluated: &EvaluatedPart,
) -> Result<Vec<WorkspaceFaceMesh>, WorkspaceError> {
    let mut out = Vec::new();
    let mut seen_features = Vec::new();
    for (part_feat_id, _slot) in evaluated.live_body_slots() {
        if seen_features.contains(&part_feat_id) {
            continue;
        }
        seen_features.push(part_feat_id);
        let Ok(fid) = FeatureId::new(part_feat_id.0) else {
            continue;
        };
        let mesh_opts = PrismMeshOptions {
            chord_error: DISPLAY_CHORD_ERROR,
            angular_error: DISPLAY_ANGULAR_ERROR,
        };
        let meshes = evaluated.tessellate_body(part_feat_id, mesh_opts)?;
        for mesh in meshes {
            out.push(WorkspaceFaceMesh {
                feature_id: fid,
                face_key: mesh.key,
                triangles: mesh.triangles,
                normals: mesh.normals,
            });
        }
    }
    Ok(out)
}

fn collect_part_browser_items(
    part: &PartDocument,
    evaluated: &EvaluatedPart,
) -> Vec<WorkspaceBrowserItem> {
    part.features()
        .features()
        .iter()
        .filter_map(|feat| {
            let fid = FeatureId::new(feat.id().0).ok()?;
            let kind = PartFeatureKind::from_definition(feat.definition())
                .map_or("Feature", PartFeatureKind::label)
                .to_owned();
            let (healthy, summary) = feature_health(evaluated, feat.id().0);
            Some(WorkspaceBrowserItem {
                id: fid,
                name: feat.name().to_owned(),
                kind,
                suppressed: feat.suppressed(),
                healthy,
                health_summary: summary,
            })
        })
        .collect()
}

fn feature_health(evaluated: &EvaluatedPart, raw_id: u64) -> (bool, String) {
    let Some(rec) = evaluated.health().iter().find(|r| r.feature.0 == raw_id) else {
        return (true, String::new());
    };
    match &rec.status {
        FeatureEvaluationStatus::Healthy | FeatureEvaluationStatus::Suppressed => {
            (true, String::new())
        }
        FeatureEvaluationStatus::Failed(err) => (false, format!("{err:?}")),
        FeatureEvaluationStatus::ConditionFailed(err) => (false, err.to_string()),
        FeatureEvaluationStatus::Blocked { drivers } => (false, format!("blocked by {drivers:?}")),
    }
}

fn parse_project_bytes(path: &Path, bytes: &[u8]) -> Result<DesignProject, WorkspaceError> {
    if let Ok(project) = serde_yaml_ng::from_slice::<DesignProject>(bytes) {
        return Ok(project);
    }
    let text = std::str::from_utf8(bytes).map_err(|e| {
        WorkspaceError::Codec(format!("project {}: invalid UTF-8: {e}", path.display()))
    })?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Project");
    let root = path.parent().unwrap_or_else(|| Path::new("."));
    let mut project = DesignProject::new(stem, root.to_path_buf());
    for line in text.lines() {
        if let Some(rest) = line.trim().strip_prefix("name:") {
            let clean = rest.trim().trim_matches('"').trim_matches('\'');
            if !clean.is_empty() {
                project = DesignProject::new(clean, root.to_path_buf());
            }
        }
    }
    Ok(project)
}
