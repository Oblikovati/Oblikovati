// SPDX-License-Identifier: GPL-2.0-only
//! The drag of sketch geometry with the pointer while Relax Mode is on (#4430).

use crate::{
    host::{commit_pointer_drag, plan_pointer_drag},
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{edited_sketch, sketch_error},
    workspace_state::PendingSketchMovePlan,
};
use oblikovati_api::{
    Error,
    wire::{PlanSketchMoveArgs, PlanSketchMoveResult},
};
use oblikovati_command_core::{SketchOverlaySampler, SketchRenderPlane};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchKernelService};
use oblikovati_storage::DocumentFiles;
use std::sync::Arc;

fn refused(cause: Error) -> WorkspaceError {
    WorkspaceError::Invalid(cause.0)
}

impl<F: DocumentFiles> Workspace<F> {
    /// The user can drag the geometry of the open sketch, and the drag can relax its relations.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.sketch_relax_mode_is_on());
    /// ```
    pub fn sketch_relax_mode_is_on(&self) -> bool {
        let document = self.state.active_document_id();
        document.is_some_and(|document| {
            edited_sketch(&self.state, document).is_ok()
                && self.state.sketch_settings_of(document).enable_relax_mode
        })
    }

    /// Move entities of the open sketch by `by` centimeters as one step of Undo. A place at most
    /// `reach` centimeters from there is sufficient. The result has the dimensions that changed and
    /// the relations that are gone.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.drag_sketch_entities(&[1], ([1.0, 0.0], 0.1)).is_err());
    /// ```
    pub fn drag_sketch_entities(
        &mut self,
        entities: &[u64],
        (by, reach): ([f64; 2], f64),
    ) -> Result<PlanSketchMoveResult, WorkspaceError> {
        let plan = self.plan_sketch_drag(entities, (by, reach))?;
        if !plan.changed {
            return Err(WorkspaceError::Invalid(format!(
                "drag of sketch entities {entities:?}: expected geometry that can move; see Relax Mode in Constraint Settings"
            )));
        }
        let changes = PlanSketchMoveResult {
            dimensions: Some(plan.dimension_changes.clone()),
            geometric: Some(plan.geometric_changes.clone()),
            ..Default::default()
        };
        commit_pointer_drag(&mut self.state, plan).map_err(refused)?;
        Ok(changes)
    }

    /// The strokes of the geometry where a drag by `by` centimeters would leave it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SketchRenderPlane;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.preview_sketch_drag(&[1], ([1.0, 0.0], 0.1), SketchRenderPlane::XY).is_none());
    /// ```
    pub fn preview_sketch_drag(
        &self,
        entities: &[u64],
        (by, reach): ([f64; 2], f64),
        plane: SketchRenderPlane,
    ) -> Option<Arc<dyn SketchOverlaySampler>> {
        let plan = self.plan_sketch_drag(entities, (by, reach)).ok()?;
        let (before, sketch, session, parameters) = self.preview_click_context()?;
        let mut shown = curves_that_moved(before, &plan.certified);
        shown.extend(entities);
        Some(SketchKernelService::preview_click(
            (None, None),
            (&shown, &[], &[]),
            (&plan.certified, plane),
            parameters,
            (&session, sketch.0),
        ))
    }

    fn plan_sketch_drag(
        &self,
        entities: &[u64],
        (by, reach): ([f64; 2], f64),
    ) -> Result<PendingSketchMovePlan, WorkspaceError> {
        let document = self.active_sketch_document()?;
        let sketch = edited_sketch(&self.state, document)?;
        let part = self.state.require_part(document)?.document();
        let sketch_index = part.sketches().wire_index(sketch).map_err(sketch_error)?;
        let request = PlanSketchMoveArgs {
            sketch_index,
            entities: Some(entities.to_vec()),
            vector: Some(by.to_vec()),
            ..Default::default()
        };
        let settings = self.state.sketch_settings_of(document);
        plan_pointer_drag(&self.state, &request, (&settings, reach)).map_err(refused)
    }
}

/// The lines, circles and arcs with a point that has a different place after the drag.
fn curves_that_moved(before: &Sketch2D, after: &Sketch2D) -> Vec<u64> {
    let moved = |id: SketchEntityId| {
        let place = |sketch: &Sketch2D| sketch.point(id).ok().map(|point| point.position);
        place(before) != place(after)
    };
    let lines = after.lines().iter();
    let lines = lines.filter(|line| line.endpoints.into_iter().any(moved));
    let circles = after.circles().iter().filter(|circle| moved(circle.center));
    let arcs = after.arcs().iter();
    let arcs = arcs.filter(|arc| [arc.center, arc.start, arc.end].into_iter().any(moved));
    let ids = lines.map(|line| line.id);
    let ids = ids.chain(circles.map(|circle| circle.id));
    ids.chain(arcs.map(|arc| arc.id)).map(|id| id.0).collect()
}
