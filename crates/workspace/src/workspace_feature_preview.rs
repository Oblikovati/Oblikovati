// SPDX-License-Identifier: GPL-2.0-only
//! The model as it will be when the user accepts the open feature panel (#4432).
//!
//! The panel values make the feature in a copy of the part, through the same path as OK. Thus the
//! picture shows exactly the result that OK gives, and a cancelled panel leaves nothing behind.

use crate::{
    part_panel_commit::{change_part, feature_kind},
    types::WorkspaceError,
    workspace::Workspace,
    workspace_desktop::{WorkspaceDisplaySnapshot, collect_part_face_meshes},
    workspace_face_mesh::WorkspaceFaceMesh,
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DocumentId, DocumentKind, ReferenceEnvelope};
use oblikovati_part::PartFeatureKind;
use oblikovati_storage::DocumentFiles;
use std::collections::BTreeMap;

/// The linear color of the faces that the feature makes or changes.
const ADDED_RGBA: [f32; 4] = [0.30, 0.72, 0.42, 1.0];
/// The same for a feature that takes material away.
const REMOVED_RGBA: [f32; 4] = [0.80, 0.30, 0.28, 1.0];

/// One preview: the document, the way to make the feature, and its values.
struct PreviewRequest {
    document: DocumentId,
    command: String,
    mode: ToolLaunchMode,
    values: BTreeMap<String, PanelValue>,
}

impl<F: DocumentFiles> Workspace<F> {
    /// The active part with the feature of the open panel, or nothing when the panel is not
    /// complete or does not make a feature.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.feature_preview().unwrap().is_none(), "no panel is open");
    /// ```
    pub fn feature_preview(&mut self) -> Result<Option<WorkspaceDisplaySnapshot>, WorkspaceError> {
        let Some(request) = self.preview_request() else {
            return Ok(None);
        };
        let Some(mut snapshot) = self.active_display_snapshot()? else {
            return Ok(None);
        };
        let mut faces = self.previewed_faces(&request)?;
        let color = change_color(&request.values);
        tint_changes(&snapshot.faces, &mut faces, color);
        if let ToolLaunchMode::Edit { target_id } = request.mode {
            tint_faces_of(target_id.raw(), &mut faces, color);
        }
        snapshot.faces = faces;
        Ok(Some(snapshot))
    }

    /// The kind of feature that OK in the open panel makes or changes in the active part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.panel_feature_kind().is_none(), "no panel is open");
    /// ```
    pub fn panel_feature_kind(&self) -> Option<PartFeatureKind> {
        let is_part = self.active_document()?.kind() == DocumentKind::Part;
        let tool = self.state.repl.active_tool()?;
        feature_kind(tool.command_id()).filter(|_| is_part)
    }

    /// Whether OK in the open panel can change a body. A work feature changes none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!workspace.panel_changes_bodies(), "no panel is open");
    /// ```
    pub fn panel_changes_bodies(&self) -> bool {
        let changes = |kind: PartFeatureKind| !kind.is_datum();
        self.panel_feature_kind().is_some_and(changes)
    }

    fn preview_request(&self) -> Option<PreviewRequest> {
        let active = self.active_document()?;
        let tool = self.state.repl.active_tool()?;
        let command = tool.command_id();
        let ready = self.panel_changes_bodies() && is_complete(tool);
        ready.then(|| PreviewRequest {
            document: active.id(),
            command: command.to_owned(),
            mode: tool.launch_mode(),
            values: tool.commit_values(),
        })
    }

    fn previewed_faces(
        &mut self,
        request: &PreviewRequest,
    ) -> Result<Vec<WorkspaceFaceMesh>, WorkspaceError> {
        let PreviewRequest {
            document,
            command,
            mode,
            values,
        } = request;
        let source = self.panel_source(*document, command, values)?;
        let mut copy = self.state.require_part(*document)?.document().clone();
        // The service of the part knows its features, thus only the new feature is evaluated.
        let eval = self.state.dependencies.part_service_mut(*document);
        change_part(&mut copy, eval, (command, *mode), values, source)?;
        let evaluated = eval.evaluate(&mut copy)?;
        collect_part_face_meshes(&copy, &evaluated)
    }
}

fn is_complete(tool: &dyn InteractiveTool) -> bool {
    tool.panel_spec().is_valid()
}

fn change_color(values: &BTreeMap<String, PanelValue>) -> [f32; 4] {
    let is_cut = |field| matches!(values.get(field), Some(PanelValue::Choice(it)) if it == "Cut");
    if ["operation", "boolean"].into_iter().any(is_cut) {
        return REMOVED_RGBA;
    }
    ADDED_RGBA
}

/// Give a color to each face that the feature made. A panel that just opened to change a feature
/// has no change yet, but the user must see what the feature does (#4425).
fn tint_faces_of(feature: u64, faces: &mut [WorkspaceFaceMesh], color: [f32; 4]) {
    let is_its_own = |face: &&mut WorkspaceFaceMesh| {
        let name = ReferenceEnvelope::decode(&face.face_key);
        !face.is_overlay && name.is_ok_and(|name| name.context == feature)
    };
    for face in faces.iter_mut().filter(is_its_own) {
        face.color = Some(color);
    }
}

/// Give a color to each face that the part does not have in this form.
fn tint_changes(before: &[WorkspaceFaceMesh], after: &mut [WorkspaceFaceMesh], color: [f32; 4]) {
    let known: BTreeMap<_, _> = before
        .iter()
        .map(|face| (&face.face_key, &face.triangles))
        .collect();
    for face in after.iter_mut().filter(|face| !face.is_overlay) {
        if known.get(&face.face_key) != Some(&&face.triangles) {
            face.color = Some(color);
        }
    }
}
