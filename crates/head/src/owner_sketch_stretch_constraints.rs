// SPDX-License-Identifier: GPL-2.0-only
//! Constraint policy evaluation, preview, and commit for 2D Sketch Stretch.
use super::super::super::*;
use super::{SketchStretchState, StretchStage};
use oblikovati_gui::{
    GuiPromptMode, GuiSketchStretchDimPolicy, GuiSketchStretchGeomPolicy, GuiStretchPromptFrequency,
};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId};
use oblikovati_session::SketchStretchOptions;
use oblikovati_viewport::ViewportSketchPreview;
use std::collections::BTreeSet;

/// Inspect driving dimensions and external geometric constraints affecting the selected entities.
pub(super) fn inspect_stretch_constraints_for_geometry(
    geometry: &Sketch2D,
    entities: &[SketchEntityId],
) -> (bool, Vec<SketchConstraintId>, bool) {
    let entity_set: BTreeSet<SketchEntityId> = entities.iter().copied().collect();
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
    let has_driving_dims = geometry.constraints().iter().any(|c| {
        !geometry.dimension_is_reference(c.id).unwrap_or(false)
            && constraint_affected_by_stretch(&c.relation, geometry, &points)
    });
    let blocking = geometry
        .constraints()
        .iter()
        .filter(|c| constraint_blocks_stretch(&c.relation, geometry, &entity_set, &points))
        .map(|c| c.id)
        .collect();
    let has_shared = geometry.has_shared_points_with_unselected(entities);
    (has_driving_dims, blocking, has_shared)
}

fn constraint_affected_by_stretch(
    relation: &PlanarConstraint,
    geometry: &Sketch2D,
    points: &BTreeSet<SketchEntityId>,
) -> bool {
    match relation {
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
}

fn constraint_blocks_stretch(
    relation: &PlanarConstraint,
    geometry: &Sketch2D,
    entities: &BTreeSet<SketchEntityId>,
    points: &BTreeSet<SketchEntityId>,
) -> bool {
    match relation {
        PlanarConstraint::Fix { point, .. } => points.contains(point),
        PlanarConstraint::Ground { points: grounded } => {
            grounded.iter().any(|p| points.contains(&p.id))
        }
        PlanarConstraint::FixCircle { circle, .. } => {
            entities.contains(circle)
                || geometry
                    .circle(*circle)
                    .is_ok_and(|shape| points.contains(&shape.center))
        }
        PlanarConstraint::Coincident { points: [a, b] }
        | PlanarConstraint::Horizontal { points: [a, b] }
        | PlanarConstraint::Vertical { points: [a, b] } => points.contains(a) ^ points.contains(b),
        PlanarConstraint::Lines { lines: [a, b], .. } => {
            entities.contains(a) ^ entities.contains(b)
        }
        PlanarConstraint::PointOnLine { point, line }
        | PlanarConstraint::Midpoint { point, line } => {
            points.contains(point) ^ entities.contains(line)
        }
        PlanarConstraint::PointOnCircularCurve { point, curve } => {
            points.contains(point) ^ entities.contains(curve)
        }
        PlanarConstraint::Concentric { curves: [a, b] }
        | PlanarConstraint::EqualRadius { curves: [a, b] } => {
            entities.contains(a) ^ entities.contains(b)
        }
        PlanarConstraint::LineTangent { line, curve, .. } => {
            entities.contains(line) ^ entities.contains(curve)
        }
        _ => false,
    }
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
    pub(super) fn enter_stretch_base(&mut self, tool: &mut SketchStretchState, base: [f64; 2]) {
        if tool.entities.is_empty() {
            self.reset_stretch_to_geometry(tool);
            return;
        }
        self.sketch_memory.triad = Some(base);
        tool.base_generation = tool.base_generation.wrapping_add(1);
        tool.has_driving_dimensions = false;
        tool.blocking_constraints.clear();
        tool.has_shared_points = false;
        tool.relax_dimensions = false;
        tool.relax_non_equation_only = false;
        tool.dim_blocked_by_never = false;
        tool.remove_constraints = false;
        if let Ok((has_dims, blocking, has_shared)) = self.inspect_stretch_constraints(tool) {
            tool.has_driving_dimensions = has_dims;
            tool.blocking_constraints = blocking;
            tool.has_shared_points = has_shared;
        }
        if tool.has_driving_dimensions {
            match self.sketch_memory.stretch_dim_policy {
                GuiSketchStretchDimPolicy::Always => {
                    tool.relax_dimensions = true;
                    tool.relax_non_equation_only = false;
                }
                GuiSketchStretchDimPolicy::IfNoEquation => {
                    tool.relax_dimensions = true;
                    tool.relax_non_equation_only = true;
                }
                GuiSketchStretchDimPolicy::Never => {
                    tool.relax_dimensions = false;
                    tool.dim_blocked_by_never = true;
                }
                GuiSketchStretchDimPolicy::Prompt => {
                    if self.sketch_memory.stretch_dim_prompt_mode == GuiPromptMode::NextSession
                        && let Some(saved) = self.sketch_memory.stretch_dim_prompt_response
                    {
                        tool.relax_dimensions = saved;
                    } else {
                        tool.stage = StretchStage::ConfirmDimRelax(base);
                        tool.prompt_frequency = GuiStretchPromptFrequency::Always;
                        self.placement_notice("Stretch: Relax dimensions?".into());
                        return;
                    }
                }
            }
        }
        self.continue_after_stretch_dim_relax(tool, base);
    }

    pub(super) fn continue_after_stretch_dim_relax(
        &mut self,
        tool: &mut SketchStretchState,
        base: [f64; 2],
    ) {
        if !tool.blocking_constraints.is_empty() || tool.has_shared_points {
            match self.sketch_memory.stretch_geom_policy {
                GuiSketchStretchGeomPolicy::Always => {
                    tool.remove_constraints = true;
                }
                GuiSketchStretchGeomPolicy::Never => {
                    tool.remove_constraints = false;
                }
                GuiSketchStretchGeomPolicy::Prompt => {
                    if self.sketch_memory.stretch_geom_prompt_mode == GuiPromptMode::NextSession
                        && let Some(saved) = self.sketch_memory.stretch_geom_prompt_response
                    {
                        tool.remove_constraints = saved;
                    } else {
                        tool.stage = StretchStage::ConfirmGeomRemove(base);
                        tool.prompt_frequency = GuiStretchPromptFrequency::Always;
                        self.placement_notice("Stretch: Remove constraints?".into());
                        return;
                    }
                }
            }
        }
        self.enter_stretch_target_stage(tool, base);
    }

    pub(super) fn respond_stretch_dim_relax(&mut self, relax: bool) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Stretch(mut tool)) = self.sketch_tool.take()
        else {
            return Err("stretch dim relax: expected an active Stretch tool".into());
        };
        let StretchStage::ConfirmDimRelax(base) = tool.stage else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Stretch(tool));
            return Err(format!(
                "stretch dim relax {relax}: expected ConfirmDimRelax stage"
            ));
        };
        if tool.prompt_frequency == GuiStretchPromptFrequency::ThisSession {
            self.sketch_memory.stretch_dim_prompt_mode = GuiPromptMode::NextSession;
            self.sketch_memory.stretch_dim_prompt_response = Some(relax);
        }
        tool.relax_dimensions = relax;
        tool.relax_non_equation_only = false;
        tool.prompt_frequency = GuiStretchPromptFrequency::Always;
        self.continue_after_stretch_dim_relax(&mut tool, base);
        self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Stretch(tool));
        Ok(true)
    }

    pub(super) fn respond_stretch_geom_remove(&mut self, remove: bool) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Stretch(mut tool)) = self.sketch_tool.take()
        else {
            return Err("stretch geom remove: expected an active Stretch tool".into());
        };
        let StretchStage::ConfirmGeomRemove(base) = tool.stage else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Stretch(tool));
            return Err(format!(
                "stretch geom remove {remove}: expected ConfirmGeomRemove stage"
            ));
        };
        if tool.prompt_frequency == GuiStretchPromptFrequency::ThisSession {
            self.sketch_memory.stretch_geom_prompt_mode = GuiPromptMode::NextSession;
            self.sketch_memory.stretch_geom_prompt_response = Some(remove);
        }
        tool.remove_constraints = remove;
        tool.prompt_frequency = GuiStretchPromptFrequency::Always;
        self.enter_stretch_target_stage(&mut tool, base);
        self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Stretch(tool));
        Ok(true)
    }

    pub(super) fn enter_stretch_target_stage(
        &mut self,
        tool: &mut SketchStretchState,
        base: [f64; 2],
    ) {
        tool.stage = StretchStage::Target(base);
        tool.pointer = Some(base);
        self.placement_notice("Stretch: Select end point".into());
    }

    fn inspect_stretch_constraints(
        &self,
        tool: &SketchStretchState,
    ) -> Result<(bool, Vec<SketchConstraintId>, bool), String> {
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
        Ok(inspect_stretch_constraints_for_geometry(
            geometry,
            &tool.entities,
        ))
    }

    fn stretch_options(tool: &SketchStretchState) -> SketchStretchOptions {
        SketchStretchOptions {
            remove_constraints: if tool.remove_constraints {
                tool.blocking_constraints.clone()
            } else {
                Vec::new()
            },
            detach_shared_points: tool.remove_constraints && tool.has_shared_points,
            relax_dimensions: tool.relax_dimensions,
            relax_non_equation_only: tool.relax_non_equation_only,
        }
    }

    pub(super) fn stretch_to_point(
        &mut self,
        tool: &mut SketchStretchState,
        base: [f64; 2],
        point: [f64; 2],
        click: bool,
    ) -> Result<bool, String> {
        tool.preview = None;
        let vector = [point[0] - base[0], point[1] - base[1]];
        if tool.dim_blocked_by_never {
            return Ok(true);
        }
        if let Some(preview) = self.compute_stretch_preview(tool, vector) {
            tool.preview = Some(preview);
        } else {
            return Ok(true);
        }
        if click {
            let edit = tool.edit;
            let opts = Self::stretch_options(tool);
            let commit = self
                .files
                .commands(edit.document)
                .map_err(|e| e.to_string())?
                .stretch_sketch_entities(edit.sketch, &tool.entities, vector, &opts);
            match commit {
                Ok(_) => {
                    tool.generation = self.capture_sketch_tool_context()?.1;
                    self.clear_geometric_picks(edit)?;
                    self.reset_stretch_to_geometry(tool);
                }
                Err(_) => {
                    tool.preview = None;
                }
            }
        }
        Ok(true)
    }

    fn compute_stretch_preview(
        &self,
        tool: &SketchStretchState,
        vector: [f64; 2],
    ) -> Option<ViewportSketchPreview> {
        let session = self.files.workspace().session(tool.edit.document).ok()?;
        let opts = Self::stretch_options(tool);
        let preview = session
            .preview_sketch_stretch(tool.edit.sketch, &tool.entities, vector, &opts)
            .ok()?;
        Some(ViewportSketchPreview::Resolved {
            plane: tool.edit.plane,
            geometry: Box::new(preview.geometry),
            members: preview.members,
        })
    }
}
