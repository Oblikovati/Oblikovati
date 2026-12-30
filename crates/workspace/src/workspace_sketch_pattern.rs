// SPDX-License-Identifier: GPL-2.0-only
//! Circular Pattern and Rectangular Pattern in the open sketch (#4430).

use crate::{
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{PanelValues, edited_sketch, tool_of},
    workspace_state::WorkspaceState,
};
use oblikovati_api::wire::CommandLineResult;
use oblikovati_command_core::{PanelValue, SketchDimensionLabel};
use oblikovati_foundation::{DocumentId, DomainError, FaceKey, PlanarCurve, Vec3};
use oblikovati_part::{DrawingProjectionFrame, EvaluatedPart, PartDocument};
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchToolSlice};
use oblikovati_storage::DocumentFiles;
use std::{borrow::Cow, collections::BTreeSet};

/// tol:approximation — the chord distance of a border curve that is not a conic, in centimeters.
const BORDER_CHORD: f64 = 1.0e-3;
/// A part at its own place, as the rows of a matrix.
const OWN_PLACE: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

type Vector = [f64; 3];

/// Make or change the pattern as one step of Undo.
pub(crate) fn place_pattern(
    state: &mut WorkspaceState,
    (document, sketch): (DocumentId, DocumentSketchId),
    (tool, values): (&SketchToolSlice, &PanelValues),
) -> Result<(), WorkspaceError> {
    state.edit_part(document, tool.undo_step_name(), |part| {
        part.edit_sketches_and_parameters(|sketches, parameters, ids, _| {
            tool.place_circular_pattern(values, (sketches, sketch), parameters, ids)
        })
    })?;
    Ok(())
}

impl<F: DocumentFiles> Workspace<F> {
    /// The values with which Circular Pattern edits the pattern `id` of the open sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.circular_pattern_values(4).is_err());
    /// ```
    pub fn circular_pattern_values(
        &self,
        id: u64,
    ) -> Result<Vec<(String, PanelValue)>, WorkspaceError> {
        let sketch = self.edited_geometry();
        let values = sketch.and_then(|it| SketchToolSlice::circular_pattern_values(it, id));
        values.ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "circular pattern {id}: expected a pattern of the open sketch"
            ))
        })
    }

    /// The angles of the circular patterns of the open sketch as labels, in sketch coordinates. A
    /// pattern that the user edits has no label, because its copies are the preview.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_pattern_labels().is_empty());
    /// ```
    pub fn sketch_pattern_labels(&self) -> Vec<SketchDimensionLabel> {
        let shown = self.sketch_before_pattern_edit();
        shown.map_or_else(Vec::new, |sketch| SketchToolSlice::pattern_labels(&sketch))
    }

    /// The entities of the open sketch that an edit of a pattern will replace. The window hides
    /// them, because the preview shows the new copies.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.replaced_pattern_copies().is_empty());
    /// ```
    pub fn replaced_pattern_copies(&self) -> BTreeSet<(u64, u64)> {
        let open = self.state.active_document_id();
        let open = open.and_then(|document| edited_sketch(&self.state, document).ok());
        let (Some(owner), Some(Cow::Owned(before)), Some(sketch)) = (
            open,
            self.sketch_before_pattern_edit(),
            self.edited_geometry(),
        ) else {
            return BTreeSet::new();
        };
        let stays = before.read_index();
        let all = sketch.read_index();
        let gone = all
            .entity_ids()
            .iter()
            .filter(|id| !stays.entity_ids().contains(id));
        gone.map(|id| (owner.0, id.0)).collect()
    }

    /// The open sketch, without the copies of the pattern that the user edits.
    fn sketch_before_pattern_edit(&self) -> Option<Cow<'_, Sketch2D>> {
        let sketch = self.edited_geometry()?;
        let active = self.state.repl.active_tool();
        let tool = active.and_then(|active| Some((tool_of(active.command_id())?, active)));
        Some(tool.map_or(Cow::Borrowed(sketch), |(tool, active)| {
            tool.without_edited_pattern(&active.commit_values(), sketch)
        }))
    }

    /// Drop the undone changes of the active part, because the user starts the edit of a pattern.
    /// Cancel then gives back the pattern as it is now, and Redo must not change it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.forget_undone_changes();
    /// assert!(ws.active_document().is_none());
    /// ```
    pub fn forget_undone_changes(&mut self) {
        let active = self.state.active_document_id();
        let open = active.and_then(|id| self.state.document_mut(id));
        if let Some(part) = open.and_then(|open| open.as_part_mut()) {
            part.forget_redo();
        }
    }

    /// Give the click to a pattern tool, which can have more than one kind of pick. `None` for
    /// the other tools.
    pub(crate) fn pick_for_pattern(
        &mut self,
        point: [f64; 2],
        radius: f64,
    ) -> Option<CommandLineResult> {
        let mut changed = self.with_active_tool(|tool, values, (sketch, parameters)| {
            tool.pattern_pick(values, (point, radius), sketch, parameters)
        })??;
        if changed.is_empty() {
            changed = self.pick_pattern_face(point).unwrap_or_default();
        }
        let mut step = CommandLineResult {
            awaiting: true,
            ..Default::default()
        };
        for (field, value) in changed {
            step = self.edit_active_tool_field(&field, value);
        }
        Some(step)
    }

    /// The fields that change when the model has a flat face behind the click and the tool waits
    /// for a boundary. The sketch has no region there.
    fn pick_pattern_face(&mut self, point: [f64; 2]) -> Option<Vec<(String, PanelValue)>> {
        let waits = self.with_active_tool(|tool, values, _| tool.wants_pattern_boundary(values));
        if waits != Some(true) {
            return None;
        }
        let [origin, x_axis, y_axis] = self.edited_sketch_axes().ok()?;
        let on_plane =
            std::array::from_fn(|i| origin[i] + point[0] * x_axis[i] + point[1] * y_axis[i]);
        let line = self.view_line_through(on_plane)?;
        let plane = DrawingProjectionFrame {
            origin,
            normal: Vec3::cross(x_axis, y_axis),
            x_direction: x_axis,
        };
        let document = self.state.active_document_id()?;
        let (evaluated, part) = self.state.pickable_part(document).ok()?;
        let border = face_border((&evaluated, part), line, plane).ok()??;
        self.with_active_tool(|tool, values, _| tool.pattern_face_pick(values, border))
    }

    /// The line from the viewer through a point of the model: its start and its direction.
    fn view_line_through(&self, at: Vector) -> Option<[Vector; 2]> {
        let camera = self.state.camera();
        let to_point = Vec3::sub(at, camera.eye);
        let shortest = oblikovati_foundation::LENGTH_TOLERANCE_CM;
        if !camera.orthographic {
            return Some([camera.eye, Vec3::normalize(to_point, shortest)?]);
        }
        let ahead = Vec3::normalize(Vec3::sub(camera.target, camera.eye), shortest)?;
        let depth = Vec3::dot(to_point, ahead);
        Some([Vec3::sub(at, Vec3::scale(ahead, depth)), ahead])
    }
}

/// The border curves of the first face on the line, in the coordinates of the plane. `None` when
/// the first face is not flat, or when the plane shows only its edge.
fn face_border(
    (evaluated, part): (&EvaluatedPart, &PartDocument),
    line: [Vector; 2],
    plane: DrawingProjectionFrame,
) -> Result<Option<Vec<PlanarCurve>>, DomainError> {
    let picked = evaluated.pick_surface(part, line, &[([0.0, f64::MAX], false)])?;
    let Some(picked) = picked else {
        return Ok(None);
    };
    let key = FaceKey::decode_hex(&picked.face_key)?;
    let frame = evaluated.planar_face_frame(key.as_bytes());
    let turned = frame.map(|[_, _, _, normal]| Vec3::dot(normal, plane.normal).abs());
    if turned.is_none_or(|cosine| cosine <= oblikovati_foundation::ANGULAR_TOLERANCE_RAD) {
        return Ok(None);
    }
    let border = border_edges((evaluated, part), &format!("face:{}", picked.face_key))?;
    let edges = EvaluatedPart::named_edge_curves(&[(evaluated, OWN_PLACE)], plane, BORDER_CHORD)?;
    let own = edges.into_iter().filter(|(_, key, _)| border.contains(key));
    Ok(Some(own.map(|(_, _, curve)| curve).collect()))
}

/// The keys of the edges in all loops of the face. The part gives the loop that is nearest to a
/// point, thus each part of the outline that no loop has yet gives the next loop.
fn border_edges(
    (evaluated, part): (&EvaluatedPart, &PartDocument),
    face: &str,
) -> Result<BTreeSet<String>, DomainError> {
    let mut left = evaluated.item_outline(part, face)?;
    let mut keys = BTreeSet::new();
    while let Some([start, end]) = left.pop() {
        let middle = std::array::from_fn(|i| 0.5 * (start[i] + end[i]));
        for edge in evaluated.edge_group(&[face.to_owned()], "Loop", middle)? {
            let lines = evaluated.item_outline(part, &edge)?;
            left.retain(|line| !lines.contains(line));
            keys.insert(edge.trim_start_matches("edge:").to_owned());
        }
    }
    Ok(keys)
}

#[cfg(test)]
#[path = "workspace_sketch_pattern_tests.rs"]
mod tests;
