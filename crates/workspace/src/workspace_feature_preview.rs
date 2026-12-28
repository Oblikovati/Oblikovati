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
use oblikovati_foundation::{
    DatumFeatureId, DocumentId, DocumentKind, FeatureId, ReferenceEnvelope,
};
use oblikovati_part::{EvaluatedPart, PartDocument, PartFeatureKind};
use oblikovati_storage::DocumentFiles;
use std::collections::{BTreeMap, BTreeSet};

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
        if !faces.iter().any(|face| face.color.is_some()) {
            self.append_removed_faces(&request, &snapshot.faces, &mut faces)?;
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
        let mut faces = collect_part_face_meshes(&copy, &evaluated)?;
        if command == "Pattern.Mirror" {
            append_mirror_plane_overlay(&copy, &evaluated, *mode, &mut faces);
        }
        Ok(faces)
    }

    fn append_removed_faces(
        &mut self,
        request: &PreviewRequest,
        current: &[WorkspaceFaceMesh],
        after: &mut Vec<WorkspaceFaceMesh>,
    ) -> Result<(), WorkspaceError> {
        let baseline = match request.mode {
            ToolLaunchMode::Edit { target_id } => self.faces_without(request.document, target_id)?,
            ToolLaunchMode::Create => current.to_vec(),
        };
        let kept: BTreeSet<Vec<u8>> = after.iter().map(|f| f.face_key.clone()).collect();
        for mut face in baseline.into_iter().filter(|f| !f.is_overlay) {
            if !kept.contains(&face.face_key) {
                face.color = Some(REMOVED_RGBA);
                face.is_overlay = true;
                after.push(face);
            }
        }
        Ok(())
    }

    fn faces_without(
        &mut self,
        document: DocumentId,
        target_id: FeatureId,
    ) -> Result<Vec<WorkspaceFaceMesh>, WorkspaceError> {
        let mut copy = self.state.require_part(document)?.document().clone();
        let _ = copy.set_suppressed(DatumFeatureId(target_id.raw()), true);
        let eval = self.state.dependencies.part_service_mut(document);
        let evaluated = eval.evaluate(&mut copy)?;
        collect_part_face_meshes(&copy, &evaluated)
    }
}

fn is_complete(tool: &dyn InteractiveTool) -> bool {
    tool.panel_spec().is_valid()
}

fn change_color(values: &BTreeMap<String, PanelValue>) -> [f32; 4] {
    let is_remove = |field| {
        matches!(
            values.get(field),
            Some(PanelValue::Choice(it)) if it == "Cut" || it == "Remove"
        )
    };
    if ["operation", "boolean"].into_iter().any(is_remove) {
        return REMOVED_RGBA;
    }
    ADDED_RGBA
}

fn append_mirror_plane_overlay(
    copy: &PartDocument,
    evaluated: &EvaluatedPart,
    mode: ToolLaunchMode,
    faces: &mut Vec<WorkspaceFaceMesh>,
) {
    let features = copy.features().features();
    let entry = match mode {
        ToolLaunchMode::Edit { target_id } => {
            features.iter().find(|f| f.id() == DatumFeatureId(target_id.raw()))
        }
        ToolLaunchMode::Create => features.last(),
    };
    let Some(entry) = entry else {
        return;
    };
    let Some((origin, normal)) = entry.definition().mirror_plane_frame(evaluated) else {
        return;
    };
    let Ok(feature_id) = FeatureId::new(entry.id().0) else {
        return;
    };
    let (center, half) = plane_quad_bounds(faces, origin, normal);
    faces.push(plane_quad_mesh(feature_id, center, normal, half));
}

fn plane_quad_bounds(
    faces: &[WorkspaceFaceMesh],
    origin: [f64; 3],
    normal: [f64; 3],
) -> ([f64; 3], f64) {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for pt in faces.iter().filter(|f| !f.is_overlay).flat_map(|f| f.triangles.iter().flatten()) {
        for i in 0..3 {
            min[i] = min[i].min(pt[i]);
            max[i] = max[i].max(pt[i]);
        }
    }
    if !min[0].is_finite() {
        return (origin, 2.0);
    }
    let mid = [0, 1, 2].map(|i| 0.5 * (min[i] + max[i]));
    let span = (0..3).map(|i| max[i] - min[i]).fold(0.0_f64, f64::max);
    let n = unit_vec(normal);
    let dist = (0..3).map(|i| (mid[i] - origin[i]) * n[i]).sum::<f64>();
    let center = [0, 1, 2].map(|i| mid[i] - dist * n[i]);
    (center, (0.65 * span).max(1.5))
}

fn plane_quad_mesh(
    feature_id: FeatureId,
    center: [f64; 3],
    normal: [f64; 3],
    half: f64,
) -> WorkspaceFaceMesh {
    let n = unit_vec(normal);
    let axis = if n[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let u = unit_vec(cross(axis, n));
    let v = cross(n, u);
    let corner = |su: f64, sv: f64| [0, 1, 2].map(|i| center[i] + su * half * u[i] + sv * half * v[i]);
    let (a, b, c, d) = (corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0));
    let neg_n = [-n[0], -n[1], -n[2]];
    WorkspaceFaceMesh {
        feature_id,
        face_key: Vec::new(),
        triangles: vec![[a, b, c], [a, c, d], [a, c, b], [a, d, c]],
        normals: vec![[n; 3], [n; 3], [neg_n; 3], [neg_n; 3]],
        color: Some(ADDED_RGBA),
        is_overlay: true,
    }
}

fn unit_vec(v: [f64; 3]) -> [f64; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len <= 1.0e-12 { [0.0, 0.0, 1.0] } else { [v[0] / len, v[1] / len, v[2] / len] }
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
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
