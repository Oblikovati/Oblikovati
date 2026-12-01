// SPDX-License-Identifier: GPL-2.0-only
//! Constraint policy evaluation, relaxed preview, and atomic commit for sketch Move.
use super::super::*;
use super::{MoveStage, SketchMoveState};
use crate::HeadSketchEdit;
use oblikovati_api::{client::Client, wire::TransformSketchArgs};
use oblikovati_gui::{GuiSketchMoveDimPolicy, GuiSketchMoveGeomPolicy};
use oblikovati_model::{
    application_prompts::ApplicationPrompt,
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchSelectionTransform,
    },
};
use oblikovati_session::SketchStretchOptions;
use oblikovati_viewport::ViewportSketchPreview;
use std::collections::BTreeSet;

fn selected_points(geometry: &Sketch2D, entities: &[SketchEntityId]) -> BTreeSet<SketchEntityId> {
    let mut points = BTreeSet::new();
    let index = geometry.read_index();
    for &entity in entities {
        if geometry.point(entity).is_ok() {
            points.insert(entity);
        }
        if let Ok(entry) = index.entity(entity) {
            points.extend(entry.points());
        }
    }
    points
}

/// Return Fix/Ground/FixCircle constraints that lock any selected entity or its owned points.
pub(super) fn blocking_fix_constraints(
    geometry: &Sketch2D,
    entities: &[SketchEntityId],
) -> Vec<SketchConstraintId> {
    let points = selected_points(geometry, entities);
    let entity_set: BTreeSet<SketchEntityId> = entities.iter().copied().collect();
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

fn has_affected_driving_dimensions(geometry: &Sketch2D, entities: &[SketchEntityId]) -> bool {
    let points = selected_points(geometry, entities);
    geometry.constraints().iter().any(|c| {
        !geometry.dimension_is_reference(c.id).unwrap_or(false)
            && match &c.relation {
                PlanarConstraint::Distance { points: [a, b], .. } => {
                    points.contains(a) ^ points.contains(b)
                }
                PlanarConstraint::Offset { point, line, .. } => {
                    let Ok(seg) = geometry.line(*line) else {
                        return false;
                    };
                    let line_moving =
                        points.contains(&seg.endpoints[0]) && points.contains(&seg.endpoints[1]);
                    points.contains(point) ^ line_moving
                }
                _ => false,
            }
    })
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
    pub(super) fn snap_move_sketch_point(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn crate::HeadWindow,
    ) -> Option<[f64; 2]> {
        let session = self.files.workspace().session(edit.document).ok()?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .ok()?
            .geometry();
        let target = [pixel[0] as f64, pixel[1] as f64];
        let mut best: Option<(f64, [f64; 2])> = None;
        for pt in geometry.points() {
            let Ok(screen) = window.sketch_pixel(edit.plane, pt.position) else {
                continue;
            };
            let dist = (screen[0] as f64 - target[0]).hypot(screen[1] as f64 - target[1]);
            if dist <= 6.0 && best.is_none_or(|(b, _)| dist < b) {
                best = Some((dist, pt.position));
            }
        }
        best.map(|(_, pos)| pos)
    }

    pub(super) fn set_move_dim_policy(
        &mut self,
        policy: GuiSketchMoveDimPolicy,
    ) -> Result<bool, String> {
        if !matches!(
            self.sketch_tool,
            Some(crate::sketch_tool::SketchToolState::Move(_))
        ) {
            return Err(format!(
                "move dim policy {policy:?}: expected an active Move tool"
            ));
        }
        self.sketch_memory.move_dim_policy = policy;
        Ok(true)
    }

    pub(super) fn set_move_geom_policy(
        &mut self,
        policy: GuiSketchMoveGeomPolicy,
    ) -> Result<bool, String> {
        if !matches!(
            self.sketch_tool,
            Some(crate::sketch_tool::SketchToolState::Move(_))
        ) {
            return Err(format!(
                "move geom policy {policy:?}: expected an active Move tool"
            ));
        }
        self.sketch_memory.move_geom_policy = policy;
        Ok(true)
    }

    pub(super) fn cancel_move_rejection(&mut self) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Move(tool)) = &self.sketch_tool else {
            return Err("move rejection: expected an active Move tool".into());
        };
        if !matches!(
            tool.stage,
            MoveStage::ZeroDisplacement | MoveStage::ConstrainedRejection
        ) {
            return Err(format!(
                "move rejection {:?}: expected a rejected endpoint",
                tool.stage
            ));
        }
        let edit = tool.edit;
        self.clear_geometric_picks(edit)?;
        let Some(crate::sketch_tool::SketchToolState::Move(tool)) = self.sketch_tool.as_mut()
        else {
            return Err("move rejection: expected an active Move tool".into());
        };
        reset_move_tool_state(tool);
        self.placement_notice("Move: Select geometry".into());
        Ok(true)
    }

    pub(super) fn enter_move_base_target(&mut self, tool: &mut SketchMoveState, base: [f64; 2]) {
        self.sketch_memory.triad = Some(base);
        tool.has_driving_dimensions = false;
        tool.relax_dimensions = false;
        tool.relax_non_equation_only = false;
        tool.blocking_constraints.clear();
        tool.remove_constraints = false;
        if !self.sketch_memory.move_copy
            && let Ok((has_dims, blocking)) = self.inspect_move_constraints(tool)
        {
            tool.has_driving_dimensions = has_dims;
            tool.blocking_constraints = blocking;
        }
        if !self.sketch_memory.move_copy && tool.has_driving_dimensions {
            match self.sketch_memory.move_dim_policy {
                GuiSketchMoveDimPolicy::Always => {
                    tool.relax_dimensions = true;
                    tool.relax_non_equation_only = false;
                }
                GuiSketchMoveDimPolicy::IfNoEquation => {
                    tool.relax_dimensions = true;
                    tool.relax_non_equation_only = true;
                }
                GuiSketchMoveDimPolicy::Never => {
                    tool.relax_dimensions = false;
                }
                GuiSketchMoveDimPolicy::Prompt => {
                    tool.stage = MoveStage::ConfirmDimRelax(base);
                    self.placement_notice("Move: Relax dimensions?".into());
                    return;
                }
            }
        }
        self.continue_after_move_dim_relax(tool, base);
    }

    fn continue_after_move_dim_relax(&mut self, tool: &mut SketchMoveState, base: [f64; 2]) {
        if !self.sketch_memory.move_copy && !tool.blocking_constraints.is_empty() {
            match self.sketch_memory.move_geom_policy {
                GuiSketchMoveGeomPolicy::Always => {
                    tool.remove_constraints = true;
                }
                GuiSketchMoveGeomPolicy::Never => {
                    tool.remove_constraints = false;
                }
                GuiSketchMoveGeomPolicy::Prompt => {
                    let frequency = self
                        .prompt_frequencies
                        .frequency(ApplicationPrompt::RemoveSketchConstraintsOnMove);
                    if !frequency.suppressed() {
                        tool.stage = MoveStage::ConfirmConstraintRemoval(base);
                        self.placement_notice("Move: Remove constraints?".into());
                        return;
                    }
                }
            }
        }
        tool.stage = MoveStage::Target(base);
        self.placement_notice("Move: Select end point".into());
    }

    pub(super) fn respond_move_dim_relax(&mut self, relax: bool) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Move(mut tool)) = self.sketch_tool.take()
        else {
            return Err("move dim relax: expected an active Move tool".into());
        };
        let MoveStage::ConfirmDimRelax(base) = tool.stage else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Move(tool));
            return Err(format!(
                "move dim relax {relax}: expected confirmation stage"
            ));
        };
        tool.relax_dimensions = relax;
        tool.relax_non_equation_only = false;
        self.continue_after_move_dim_relax(&mut tool, base);
        self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Move(tool));
        Ok(true)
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

    fn inspect_move_constraints(
        &self,
        tool: &SketchMoveState,
    ) -> Result<(bool, Vec<SketchConstraintId>), String> {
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
        let has_dims = has_affected_driving_dimensions(geometry, &tool.entities);
        let blocking = blocking_fix_constraints(geometry, &tool.entities);
        Ok((has_dims, blocking))
    }

    fn move_options(tool: &SketchMoveState) -> SketchStretchOptions {
        SketchStretchOptions {
            remove_constraints: if tool.remove_constraints {
                tool.blocking_constraints.clone()
            } else {
                Vec::new()
            },
            detach_shared_points: false,
            relax_dimensions: tool.relax_dimensions,
            relax_non_equation_only: tool.relax_non_equation_only,
        }
    }

    fn uses_relaxed_move(&self, tool: &SketchMoveState) -> bool {
        !self.sketch_memory.move_copy
            && (tool.relax_dimensions
                || (tool.remove_constraints && !tool.blocking_constraints.is_empty()))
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
        } else if self.uses_relaxed_move(tool) {
            let opts = Self::move_options(tool);
            session
                .preview_sketch_stretch(tool.edit.sketch, &tool.entities, vector, &opts)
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
        } else if self.uses_relaxed_move(tool) {
            let opts = Self::move_options(tool);
            self.files
                .commands(tool.edit.document)
                .map_err(|e| e.to_string())?
                .move_sketch_entities_with_options(tool.edit.sketch, &tool.entities, vector, &opts)
                .map_err(|e| e.to_string())?;
        } else {
            let request = self.sketch_move_request(tool.edit, &tool.entities, vector)?;
            Client::new(self.document_host())
                .sketch()
                .transform(&request)
                .map_err(|e| e.to_string())?;
        }
        tool.generation = self.capture_sketch_tool_context()?.1;
        self.clear_geometric_picks(tool.edit)?;
        reset_move_tool_state(tool);
        self.placement_notice("Move: Select geometry".into());
        Ok(())
    }
}

fn reset_move_tool_state(tool: &mut SketchMoveState) {
    tool.stage = MoveStage::Geometry;
    tool.entities.clear();
    tool.has_driving_dimensions = false;
    tool.relax_dimensions = false;
    tool.relax_non_equation_only = false;
    tool.blocking_constraints.clear();
    tool.remove_constraints = false;
    tool.pointer = None;
    tool.preview = None;
}
