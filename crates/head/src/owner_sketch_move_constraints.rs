// SPDX-License-Identifier: GPL-2.0-only
//! Constraint-removal confirmation, relaxed preview, and atomic commit for sketch Move.
use super::super::*;
use super::{MoveStage, SketchMoveState};
use crate::HeadSketchEdit;
use oblikovati_api::{client::Client, wire::TransformSketchArgs};
use oblikovati_model::{
    application_prompts::ApplicationPrompt,
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchSelectionTransform,
    },
};
use oblikovati_viewport::ViewportSketchPreview;
use std::collections::BTreeSet;

/// Return Fix/Ground/FixCircle constraints that lock any selected entity or its owned points.
pub(super) fn blocking_fix_constraints(
    geometry: &Sketch2D,
    entities: &[SketchEntityId],
) -> Vec<SketchConstraintId> {
    let mut points = BTreeSet::new();
    let entity_set: BTreeSet<SketchEntityId> = entities.iter().copied().collect();
    let index = geometry.read_index();
    for &entity in entities {
        if geometry.point(entity).is_ok() {
            points.insert(entity);
        }
        if let Ok(entry) = index.entity(entity) {
            points.extend(entry.points());
        }
    }
    geometry
        .constraints()
        .iter()
        .filter(|c| match &c.relation {
            PlanarConstraint::Fix { point, .. } => points.contains(point),
            PlanarConstraint::Ground { points: grounded } => {
                grounded.iter().any(|p| points.contains(&p.id))
            }
            PlanarConstraint::FixCircle { circle, .. } => {
                entity_set.contains(circle)
                    || geometry
                        .circle(*circle)
                        .is_ok_and(|shape| points.contains(&shape.center))
            }
            _ => false,
        })
        .map(|c| c.id)
        .collect()
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn enter_move_base_target(&mut self, tool: &mut SketchMoveState, base: [f64; 2]) {
        self.sketch_memory.triad = Some(base);
        tool.blocking_constraints.clear();
        tool.remove_constraints = false;
        if !self.sketch_memory.move_copy
            && let Ok(blocking) = self.blocking_move_constraints(tool)
            && !blocking.is_empty()
        {
            tool.blocking_constraints = blocking;
            let frequency = self
                .prompt_frequencies
                .frequency(ApplicationPrompt::RemoveSketchConstraintsOnMove);
            if !frequency.suppressed() {
                tool.stage = MoveStage::ConfirmConstraintRemoval(base);
                self.placement_notice("Move: Remove constraints?".into());
                return;
            }
        }
        tool.stage = MoveStage::Target(base);
        self.placement_notice("Move: Select end point".into());
    }

    pub(super) fn respond_move_constraint_removal(&mut self, remove: bool) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Move(tool)) = self.sketch_tool.as_mut()
        else {
            return Err("move constraint removal: expected an active Move tool".into());
        };
        let MoveStage::ConfirmConstraintRemoval(base) = tool.stage else {
            return Err(format!(
                "move constraint removal {remove}: expected confirmation stage"
            ));
        };
        tool.remove_constraints = remove;
        tool.stage = MoveStage::Target(base);
        self.placement_notice("Move: Select end point".into());
        Ok(true)
    }

    fn blocking_move_constraints(
        &self,
        tool: &SketchMoveState,
    ) -> Result<Vec<SketchConstraintId>, String> {
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|e| e.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(tool.edit.sketch)
            .map_err(|e| e.to_string())?
            .geometry();
        Ok(blocking_fix_constraints(geometry, &tool.entities))
    }

    pub(super) fn preview_move_with_constraints(
        &self,
        tool: &SketchMoveState,
        vector: [f64; 2],
    ) -> Result<ViewportSketchPreview, String> {
        self.require_move_transaction_clear(tool.edit.document)?;
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|e| e.to_string())?;
        if let Ok(placed) = session.snapshot().sketches.get(tool.edit.sketch)
            && !tool.entities.is_empty()
            && tool.entities.iter().all(|id| placed.image(*id).is_some())
        {
            let rects: Vec<[[f64; 2]; 4]> = tool
                .entities
                .iter()
                .filter_map(|id| placed.image(*id))
                .map(|img| img.corners().map(|c| [c[0] + vector[0], c[1] + vector[1]]))
                .collect();
            return crate::owner::sketch_tools_gui::sketch_image::props::image_boundary_preview(
                tool.edit.plane,
                &rects,
            )
            .ok_or_else(|| "move image preview: failed to build preview".into());
        }
        let preview = if self.sketch_memory.move_copy {
            session
                .preview_sketch_copy(tool.edit.sketch, &tool.entities, vector)
                .map_err(|e| e.to_string())?
        } else if tool.remove_constraints && !tool.blocking_constraints.is_empty() {
            session
                .preview_sketch_transform_without_constraints(
                    tool.edit.sketch,
                    &tool.entities,
                    &tool.blocking_constraints,
                    SketchSelectionTransform::Move(vector),
                )
                .map_err(|e| e.to_string())?
        } else {
            session
                .preview_sketch_transform(
                    tool.edit.sketch,
                    &tool.entities,
                    SketchSelectionTransform::Move(vector),
                )
                .map_err(|e| e.to_string())?
        };
        Ok(ViewportSketchPreview::Resolved {
            plane: tool.edit.plane,
            geometry: Box::new(preview.geometry),
            members: preview.members,
        })
    }

    fn sketch_move_request(
        &self,
        edit: HeadSketchEdit,
        entities: &[SketchEntityId],
        vector: [f64; 2],
    ) -> Result<TransformSketchArgs, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?;
        let snapshot = session.snapshot();
        let sketch_index =
            crate::sketch_geometric::wire_sketch_index(&snapshot.sketches, edit.sketch)?;
        let scale = snapshot.parameters.units().working_scale();
        Ok(TransformSketchArgs {
            sketch_index,
            op: if self.sketch_memory.move_copy {
                "copy"
            } else {
                "move"
            }
            .into(),
            entities: Some(entities.iter().map(|id| id.0).collect()),
            vector: Some(vector.map(|v| v * scale).to_vec()),
            ..Default::default()
        })
    }

    pub(super) fn commit_sketch_move(
        &mut self,
        tool: &mut SketchMoveState,
        vector: [f64; 2],
    ) -> Result<(), String> {
        let image_ids: Vec<SketchEntityId> = self
            .files
            .workspace()
            .session(tool.edit.document)
            .ok()
            .and_then(|s| s.snapshot().sketches.get(tool.edit.sketch).ok())
            .map(|placed| {
                tool.entities
                    .iter()
                    .copied()
                    .filter(|id| placed.image(*id).is_some())
                    .collect()
            })
            .unwrap_or_default();
        if !image_ids.is_empty() && image_ids.len() == tool.entities.len() {
            let sketch = tool.edit.sketch;
            self.files
                .commands(tool.edit.document)
                .map_err(|e| e.to_string())?
                .run("Move", |snapshot, _| {
                    for id in &image_ids {
                        snapshot
                            .sketches
                            .translate_image(sketch, *id, vector)
                            .map_err(|e| e.to_string())?;
                    }
                    Ok::<(), String>(())
                })
                .map_err(|e| e.to_string())?;
        } else if !self.sketch_memory.move_copy
            && tool.remove_constraints
            && !tool.blocking_constraints.is_empty()
        {
            self.commit_relaxed_move(tool, vector)?;
        } else {
            let request = self.sketch_move_request(tool.edit, &tool.entities, vector)?;
            Client::new(self.document_host())
                .sketch()
                .transform(&request)
                .map_err(|e| e.to_string())?;
        }
        tool.generation = self.capture_sketch_tool_context()?.1;
        self.clear_geometric_picks(tool.edit)?;
        tool.stage = MoveStage::Geometry;
        tool.entities.clear();
        tool.blocking_constraints.clear();
        tool.remove_constraints = false;
        tool.preview = None;
        tool.pointer = None;
        self.placement_notice("Move: Select geometry".into());
        Ok(())
    }

    fn commit_relaxed_move(
        &mut self,
        tool: &mut SketchMoveState,
        vector: [f64; 2],
    ) -> Result<(), String> {
        self.files
            .commands(tool.edit.document)
            .map_err(|e| e.to_string())?
            .transform_sketch_entities_without_constraints(
                tool.edit.sketch,
                &tool.entities,
                &tool.blocking_constraints,
                SketchSelectionTransform::Move(vector),
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}
