// SPDX-License-Identifier: GPL-2.0-only
//! The model as it will be when the user accepts the open feature panel (#4432).
//!
//! The panel values make the feature in a copy of the part, through the same path as OK. Thus the
//! picture shows exactly the result that OK gives, and a cancelled panel leaves nothing behind.

use crate::{
    part_panel_commit::{change_part, feature_kind, give_parameters, refused_values},
    types::WorkspaceError,
    workspace::Workspace,
    workspace_desktop::{
        WorkspaceDisplaySnapshot, collect_part_browser_items, collect_part_face_meshes,
    },
    workspace_face_mesh::{ResultNotes, WorkspaceBrowserItem, WorkspaceFaceMesh},
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_foundation::{
    DatumFeatureId, Defect, DocumentId, DocumentKind, FeatureId, ReferenceEnvelope,
};
use oblikovati_part::{
    EvaluatedPart, PartDocument, PartFeatureKind, PartFeatureSlice, ShownLocator,
};
use oblikovati_storage::DocumentFiles;
use std::collections::{BTreeMap, BTreeSet};

/// The linear color of the faces that the feature makes or changes.
const ADDED_RGBA: [f32; 4] = [0.30, 0.72, 0.42, 1.0];
/// The same for a feature that takes material away.
const REMOVED_RGBA: [f32; 4] = [0.80, 0.30, 0.28, 1.0];

impl WorkspaceDisplaySnapshot {
    /// The linear color of the faces that an open panel makes or changes.
    pub const ADDED_RGBA: [f32; 4] = ADDED_RGBA;

    /// True for a face with the color of a face that the previewed feature makes, changes or removes.
    ///
    /// # Example
    /// ```ignore
    /// let changed = snapshot.faces.iter().filter(|face| WorkspaceDisplaySnapshot::is_changed_face(face));
    /// ```
    pub fn is_changed_face(face: &WorkspaceFaceMesh) -> bool {
        [ADDED_RGBA, REMOVED_RGBA].map(Some).contains(&face.color)
    }

    /// Give [`Self::ADDED_RGBA`] to each face that `before` does not have in this form, and count
    /// these faces. A panel that is not a part feature draws its preview with it.
    ///
    /// # Example
    /// ```ignore
    /// let is_changed = changed.tint_added_faces(&before) > 0;
    /// ```
    pub fn tint_added_faces(&mut self, before: &Self) -> usize {
        tint_changes(&before.faces, &mut self.faces, ADDED_RGBA)
    }
}

/// The faces of the previewed part, the texts about its result, and the health of its features.
type PreviewedFaces = (
    Vec<WorkspaceFaceMesh>,
    ResultNotes,
    Option<ShownLocator>,
    Vec<WorkspaceBrowserItem>,
);

/// One preview: the document, the way to make the feature, and its values.
pub(crate) struct PreviewRequest {
    pub(crate) document: DocumentId,
    command: String,
    mode: ToolLaunchMode,
    values: BTreeMap<String, PanelValue>,
}

impl PreviewRequest {
    /// The feature that the panel changes; `None` for a new one.
    fn edited_feature(&self) -> Option<DatumFeatureId> {
        match self.mode {
            ToolLaunchMode::Edit { target_id } => Some(DatumFeatureId(target_id.raw())),
            ToolLaunchMode::Create => None,
        }
    }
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
        let (mut faces, notes, display, rows) = self.previewed_faces(&request)?;
        let color = change_color(&request.values);
        tint_changes(&snapshot.faces, &mut faces, color);
        if let ToolLaunchMode::Edit { target_id } = request.mode {
            tint_faces_of(target_id.raw(), &mut faces, color);
        }
        if !faces.iter().any(|face| face.color.is_some()) {
            self.mark_against_baseline(&request, &snapshot.faces, &mut faces)?;
        }
        (snapshot.faces, snapshot.result_notes) = (faces, notes);
        (snapshot.result_display, snapshot.browser_features) = (display, rows);
        Ok(Some(snapshot))
    }

    /// The reason why OK in the open panel cannot make its feature from these values. An empty
    /// selection field has its own hint in the panel, thus it gives no reason here.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.panel_refusal().is_none(), "no panel is open");
    /// ```
    pub fn panel_refusal(&mut self) -> Option<String> {
        let request = self.preview_request()?;
        let source = self.panel_source(request.document, &request.command, &request.values);
        let source = match source {
            Ok(source) => source,
            Err(cause) => return Some(cause.to_string()),
        };
        let part = self.state.require_part(request.document).ok()?;
        let mut copy = part.document().clone();
        let eval = self.state.dependencies.part_service_mut(request.document);
        let way = (&request.command as &str, request.mode);
        refused_values(&mut copy, eval, way, &request.values, source)
    }

    /// Why the open panel can never use one of `items` in `field`. The pick then changes nothing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.pick_refusal("edges", &[]).is_none(), "no panel is open");
    /// ```
    pub fn pick_refusal(&mut self, field: &str, items: &[String]) -> Option<String> {
        let slice = PartFeatureSlice::new(self.panel_feature_kind()?);
        let document = self.active_document_id()?;
        let part = self.state.require_part(document).ok()?;
        let mut copy = part.document().clone();
        let eval = self.state.dependencies.part_service_mut(document);
        let mut items = items.iter();
        items.find_map(|item| slice.pick_refusal(&mut copy, eval, field, item))
    }

    /// The edges and the faces that stopped the last call of [`Self::feature_preview`]. The list is
    /// empty when the kernel names no cause. Call it before another evaluation of the part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.preview_defects().is_empty(), "no panel is open");
    /// ```
    pub fn preview_defects(&mut self) -> Vec<Defect> {
        let Some(request) = self.preview_request() else {
            return Vec::new();
        };
        let eval = self.state.dependencies.part_service_mut(request.document);
        eval.last_defects()
    }

    /// The document and the parameter of a size in the panel of an existing feature. A new feature
    /// gets its parameters with OK, thus it has none here.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.panel_field_parameter("distance").is_none(), "no panel is open");
    /// ```
    pub fn panel_field_parameter(&self, field: &str) -> Option<(u64, u64)> {
        let active = self.active_document()?;
        let part = active.as_part()?.document();
        let ToolLaunchMode::Edit { target_id } = self.state.repl.active_tool()?.launch_mode()
        else {
            return None;
        };
        let feature = DatumFeatureId(target_id.raw());
        let parameter = PartFeatureSlice::field_parameter(part, feature, field)?;
        Some((active.id().raw(), parameter))
    }

    /// Give the sizes of the feature in the open edit panel parameters of their own, in one undo
    /// step. A panel of a new feature changes nothing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// workspace.give_panel_parameters().expect("no panel is open");
    /// ```
    pub fn give_panel_parameters(&mut self) -> Result<(), WorkspaceError> {
        let mode = self.state.repl.active_tool().map(|tool| tool.launch_mode());
        let active = self.active_document_id();
        let (Some(ToolLaunchMode::Edit { target_id }), Some(document)) = (mode, active) else {
            return Ok(());
        };
        give_parameters(&mut self.state, document, target_id)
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
        self.complete_request()
            .filter(|_| self.panel_changes_bodies())
    }

    /// The feature of the open panel, when each of its fields has a value.
    pub(crate) fn complete_request(&self) -> Option<PreviewRequest> {
        self.panel_feature_kind()?;
        let active = self.active_document()?;
        let tool = self.state.repl.active_tool()?;
        is_complete(tool).then(|| PreviewRequest {
            document: active.id(),
            command: tool.command_id().to_owned(),
            mode: tool.launch_mode(),
            values: tool.commit_values(),
        })
    }

    fn previewed_faces(
        &mut self,
        request: &PreviewRequest,
    ) -> Result<PreviewedFaces, WorkspaceError> {
        let (copy, evaluated) = self.previewed_part(request)?;
        let detail = self.state.display_detail();
        let mut faces = collect_part_face_meshes(&copy, &evaluated, detail)?;
        if request.command == "Pattern.Mirror" {
            append_mirror_plane_overlay(&copy, &evaluated, request.mode, &mut faces);
        }
        let edited = request.edited_feature();
        let notes = ResultNotes {
            lines: PartFeatureSlice::result_lines(&copy, &evaluated, edited),
            fault: PartFeatureSlice::result_fault(&copy, edited),
        };
        let display = PartFeatureSlice::result_display(&copy, &evaluated, edited, &request.values);
        let rows = collect_part_browser_items(&copy, &evaluated);
        Ok((faces, notes, display, rows))
    }

    /// A copy of the part that has the feature of the panel, and its result.
    pub(crate) fn previewed_part(
        &mut self,
        request: &PreviewRequest,
    ) -> Result<(PartDocument, EvaluatedPart), WorkspaceError> {
        let doc = request.document;
        let source = self.panel_source(doc, &request.command, &request.values)?;
        let mut copy = self.state.require_part(doc)?.document().clone();
        let eval = self.state.dependencies.part_service_mut(doc);
        let target = (&request.command as &str, request.mode);
        change_part(&mut copy, eval, target, &request.values, source)?;
        let evaluated = eval.evaluate(&mut copy)?;
        Ok((copy, evaluated))
    }

    /// Compare with the part that does not have the feature. An occurrence of a pattern has the name
    /// of its source, thus its own name does not tell that the pattern made it.
    fn mark_against_baseline(
        &mut self,
        request: &PreviewRequest,
        current: &[WorkspaceFaceMesh],
        after: &mut Vec<WorkspaceFaceMesh>,
    ) -> Result<(), WorkspaceError> {
        let baseline = match request.mode {
            ToolLaunchMode::Edit { target_id: id } => self.faces_without(request.document, id)?,
            ToolLaunchMode::Create => current.to_vec(),
        };
        // A face that the occurrences only cut is not a part of them.
        if tint_new_faces(&baseline, after, change_color(&request.values)) == 0 {
            append_removed_faces(baseline, after);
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
        collect_part_face_meshes(&copy, &evaluated, self.state.display_detail())
    }
}

fn append_removed_faces(baseline: Vec<WorkspaceFaceMesh>, after: &mut Vec<WorkspaceFaceMesh>) {
    let kept: BTreeSet<Vec<u8>> = after.iter().map(|f| f.face_key.clone()).collect();
    for mut face in baseline {
        if !face.is_overlay && !kept.contains(&face.face_key) {
            (face.color, face.is_overlay) = (Some(REMOVED_RGBA), true);
            after.push(face);
        }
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
        ToolLaunchMode::Edit { target_id } => features.iter().find(|f| f.id().0 == target_id.raw()),
        ToolLaunchMode::Create => features.last(),
    };
    let Some(entry) = entry else { return };
    if let (Ok(id), Some((origin, normal))) = (
        FeatureId::new(entry.id().0),
        entry.definition().mirror_plane_frame(evaluated),
    ) {
        let (center, half) = plane_quad_bounds(faces, origin, normal);
        faces.push(plane_quad_mesh(id, center, normal, half));
    }
}

fn faces_bbox(faces: &[WorkspaceFaceMesh]) -> Option<([f64; 3], [f64; 3])> {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let pts = faces
        .iter()
        .filter(|f| !f.is_overlay)
        .flat_map(|f| f.triangles.iter().flatten());
    for pt in pts {
        for i in 0..3 {
            min[i] = min[i].min(pt[i]);
            max[i] = max[i].max(pt[i]);
        }
    }
    min[0].is_finite().then_some((min, max))
}

fn plane_quad_bounds(
    faces: &[WorkspaceFaceMesh],
    origin: [f64; 3],
    normal: [f64; 3],
) -> ([f64; 3], f64) {
    let Some((min, max)) = faces_bbox(faces) else {
        return (origin, 2.0);
    };
    let mid = [0, 1, 2].map(|i| 0.5 * (min[i] + max[i]));
    let span = (0..3).map(|i| max[i] - min[i]).fold(0.0_f64, f64::max);
    let n = unit_vec(normal);
    let dist = (0..3).map(|i| (mid[i] - origin[i]) * n[i]).sum::<f64>();
    let center = [0, 1, 2].map(|i| mid[i] - dist * n[i]);
    (center, (0.65 * span).max(1.5))
}

fn plane_corners(center: [f64; 3], n: [f64; 3], half: f64) -> [[f64; 3]; 4] {
    let axis = if n[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = unit_vec(cross(axis, n));
    let v = cross(n, u);
    let pt = |su: f64, sv: f64| [0, 1, 2].map(|i| center[i] + su * half * u[i] + sv * half * v[i]);
    [pt(-1.0, -1.0), pt(1.0, -1.0), pt(1.0, 1.0), pt(-1.0, 1.0)]
}

fn plane_quad_mesh(
    feature_id: FeatureId,
    center: [f64; 3],
    normal: [f64; 3],
    half: f64,
) -> WorkspaceFaceMesh {
    let n = unit_vec(normal);
    let neg_n = [-n[0], -n[1], -n[2]];
    let [a, b, c, d] = plane_corners(center, n, half);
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
    if len <= 1.0e-12 {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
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

/// Give a color to each face that the part does not have in this form, and count these faces.
fn tint_changes(
    before: &[WorkspaceFaceMesh],
    after: &mut [WorkspaceFaceMesh],
    color: [f32; 4],
) -> usize {
    let known: BTreeMap<_, _> = before
        .iter()
        .map(|face| (&face.face_key, &face.triangles))
        .collect();
    let is_new = |face: &&mut WorkspaceFaceMesh| {
        !face.is_overlay && known.get(&face.face_key) != Some(&&face.triangles)
    };
    let new = after.iter_mut().filter(is_new);
    new.map(|face| face.color = Some(color)).count()
}

/// Give a color to each face that the part does not have at all, and count these faces.
fn tint_new_faces(
    before: &[WorkspaceFaceMesh],
    after: &mut [WorkspaceFaceMesh],
    color: [f32; 4],
) -> usize {
    let known: BTreeSet<_> = before.iter().map(|face| &face.face_key).collect();
    let is_new =
        |face: &&mut WorkspaceFaceMesh| !face.is_overlay && !known.contains(&face.face_key);
    let new = after.iter_mut().filter(is_new);
    new.map(|face| face.color = Some(color)).count()
}
