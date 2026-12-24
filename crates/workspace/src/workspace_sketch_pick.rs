// SPDX-License-Identifier: GPL-2.0-only

//! Mouse picks in the 2D sketch that the user edits (#4308).
//!
//! The viewport gives a position on the sketch plane. A position near an entity selects that entity,
//! and each other position is a free point.

use crate::{
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{edited_sketch, tool_session},
};
use oblikovati_api::{types::SketchEntityKind, wire::CommandLineResult};
use oblikovati_command_core::{SketchOverlaySampler, SketchRenderPlane, ToolPick};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchKernelService};
use oblikovati_storage::DocumentFiles;
use std::sync::Arc;

/// The role of a picked sketch point; each other entity is a curve.
const POINT_ROLE: &str = "point";
const CURVE_ROLE: &str = "curve";

impl<F: DocumentFiles> Workspace<F> {
    /// The origin and the two axes of the edited sketch in model space.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.edited_sketch_axes().is_err());
    /// ```
    pub fn edited_sketch_axes(&mut self) -> Result<[[f64; 3]; 3], WorkspaceError> {
        let document = self.active_sketch_document()?;
        let sketch = edited_sketch(&self.state, document)?;
        let evaluated = self.evaluate_part(document)?;
        let part = self.state.require_part(document)?.document();
        evaluated
            .sketch_axes(part, sketch)
            .map_err(WorkspaceError::Invalid)
    }

    /// The entity of the edited sketch at most `radius` from `point`, with its nearest position.
    /// All lengths are in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.sketch_entity_near([0.0, 0.0], 0.5), None);
    /// ```
    pub fn sketch_entity_near(&self, point: [f64; 2], radius: f64) -> Option<(u64, [f64; 2])> {
        let found = SketchKernelService::pick_nearest(self.edited_geometry()?, point, radius)?;
        Some((found.entity.0, found.position))
    }

    /// Each entity of the edited sketch at most `radius` from `point`, with its kind: first the
    /// points and then the curves, the nearest one first. All lengths are in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_entities_near([0.0, 0.0], 0.5).is_empty());
    /// ```
    pub fn sketch_entities_near(
        &self,
        point: [f64; 2],
        radius: f64,
    ) -> Vec<(u64, SketchEntityKind)> {
        let Some(sketch) = self.edited_geometry() else {
            return Vec::new();
        };
        let near = SketchKernelService::pick_all_near(sketch, point, radius).into_iter();
        near.filter_map(|found| Some((found.entity.0, sketch.entity_kind(found.entity).ok()?)))
            .collect()
    }

    /// The place of the nearest sketch point at most `radius` from `point`, in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.sketch_point_near([0.0, 0.0], 0.5), None);
    /// ```
    pub fn sketch_point_near(&self, point: [f64; 2], radius: f64) -> Option<[f64; 2]> {
        let sketch = self.edited_geometry()?;
        let near = SketchKernelService::pick_all_near(sketch, point, radius).into_iter();
        let mut points = near.filter_map(|found| sketch.point(found.entity).ok());
        points.next().map(|found| found.position)
    }

    /// Give a click on the sketch plane to the active sketch tool. A tool that has all its picks
    /// changes the sketch as one undo step.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.pick_with_sketch_tool([1.0, 2.0], 0.1).error.is_empty());
    /// ```
    pub fn pick_with_sketch_tool(&mut self, point: [f64; 2], radius: f64) -> CommandLineResult {
        let pick = self.sketch_pick_at(point, radius);
        let step = self.state.repl.apply_viewport_pick(pick);
        self.commit_finished_tool(step)
    }

    /// True when the view must turn to a sketch that the user opens (part options).
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).looks_at_sketch_plane());
    /// ```
    pub fn looks_at_sketch_plane(&self) -> bool {
        let options = &self.state.shell.part_options;
        options
            .look_at_sketch_plane
            .as_deref()
            .copied()
            .unwrap_or(true)
    }

    /// The strokes for a cursor position of the edited sketch and its pick radius: the selected
    /// entities and `marked` entities, the entity at the cursor, and what a click of the active sketch tool makes. `plane` has the axes of [`Self::edited_sketch_axes`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SketchRenderPlane;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.preview_sketch_click(None, SketchRenderPlane::XY, &[]).is_none());
    /// ```
    pub fn preview_sketch_click(
        &self,
        cursor: Option<([f64; 2], f64)>,
        plane: SketchRenderPlane,
        marked: &[u64],
    ) -> Option<Arc<dyn SketchOverlaySampler>> {
        let sketch = self.edited_geometry()?;
        let document = self.state.active_document_id()?;
        let sketch_id = edited_sketch(&self.state, document).ok()?;
        let session = tool_session(&self.state, document).ok()?;
        let part = self.state.require_part(document);
        let parameters = part.ok()?.document().parameters();
        let tool = self.state.repl.active_tool();
        let values = tool.map(|tool| tool.commit_values()).unwrap_or_default();
        let command = tool.map(|tool| (tool.command_id(), &values));
        let pick = cursor.map(|(point, radius)| self.sketch_pick_at(point, radius));
        let mut strong = self.selected_sketch_entities();
        strong.extend(
            marked
                .iter()
                .filter(|id| sketch.entity_kind(SketchEntityId(**id)).is_ok()),
        );
        Some(SketchKernelService::preview_click(
            command,
            pick.as_ref(),
            &strong,
            (sketch, plane),
            parameters,
            (&session, sketch_id.0),
        ))
    }

    fn active_sketch_document(&self) -> Result<DocumentId, WorkspaceError> {
        self.state.active_document_id().ok_or_else(|| {
            WorkspaceError::Invalid("edited sketch: expected an active part, got none".into())
        })
    }

    pub(crate) fn edited_geometry(&self) -> Option<&Sketch2D> {
        let document = self.state.active_document_id()?;
        let sketch = edited_sketch(&self.state, document).ok()?;
        let part = self.state.require_part(document).ok()?.document();
        part.sketches()
            .get(sketch)
            .ok()
            .map(|placed| placed.geometry())
    }
}

/// The entity at most the radius from the point as a pick of a tool. With `curve_points`, the ends
/// and the centers of the curves come before the curves.
pub(crate) fn entity_pick(
    sketch: &Sketch2D,
    (point, radius): ([f64; 2], f64),
    curve_points: bool,
) -> Option<ToolPick> {
    let found = if curve_points {
        let near = SketchKernelService::pick_all_near(sketch, point, radius);
        near.into_iter().next()?
    } else {
        SketchKernelService::pick_nearest(sketch, point, radius)?
    };
    let [x, y] = found.position;
    let is_curve = found.curve.is_some();
    Some(ToolPick::Entity {
        id: format!("{}@{x} cm,{y} cm", found.entity.0),
        role: if is_curve { CURVE_ROLE } else { POINT_ROLE }.into(),
    })
}
