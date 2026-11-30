// SPDX-License-Identifier: GPL-2.0-only
//! Constraint policy evaluation, angle parsing, preview, and commit for 2D Sketch Rotate.
use super::super::super::*;
use super::{RotateStage, SketchRotateState};
use oblikovati_gui::{GuiSketchRotateDimPolicy, GuiSketchRotateGeomPolicy};
use oblikovati_model::{
    parameter::ParameterCollection,
    quantity::Dimension,
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchCopyOperation, SketchEntityId,
        SketchSelectionTransform,
    },
};
use oblikovati_viewport::ViewportSketchPreview;
use std::collections::BTreeSet;

/// Return geometric constraints that block rotating the selected entities rigidly.
pub(super) fn blocking_rotate_constraints(
    geometry: &Sketch2D,
    entities: &[SketchEntityId],
) -> (Vec<SketchConstraintId>, bool) {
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
    let blocking = geometry
        .constraints()
        .iter()
        .filter(|c| constraint_blocks_rotation(&c.relation, geometry, &entity_set, &points))
        .map(|c| c.id)
        .collect();
    let has_shared = geometry.has_shared_points_with_unselected(entities);
    (blocking, has_shared)
}

fn constraint_blocks_rotation(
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
        PlanarConstraint::LineHorizontal { line } | PlanarConstraint::LineVertical { line } => {
            entities.contains(line)
        }
        PlanarConstraint::EllipseAxisAlignment { ellipse, .. } => entities.contains(ellipse),
        PlanarConstraint::Coincident { points: [a, b] } => points.contains(a) ^ points.contains(b),
        PlanarConstraint::Horizontal { points: [a, b] }
        | PlanarConstraint::Vertical { points: [a, b] } => points.contains(a) || points.contains(b),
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

pub(super) fn evaluate_rotate_angle(
    parameters: &ParameterCollection<u64>,
    text: &str,
    copy: bool,
) -> (Option<f64>, bool) {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return (None, false);
    }
    let radians = parse_angle_radians(parameters, trimmed);
    let Some(radians) = radians.filter(|v| v.is_finite()) else {
        return (None, true);
    };
    if !copy && (radians.to_degrees().abs() - 360.0).abs() < 1e-9 {
        return (None, true);
    }
    (Some(radians), false)
}

fn parse_angle_radians(parameters: &ParameterCollection<u64>, source: &str) -> Option<f64> {
    if let Ok(quantity) = parameters.evaluate_expression(source) {
        if quantity.dimension == Dimension::Angle {
            return Some(quantity.value);
        }
        if quantity.dimension == Dimension::Unitless {
            return Some(quantity.value.to_radians());
        }
    }
    if let Ok(quantity) = parameters.units().parse(source, Dimension::Angle)
        && quantity.dimension == Dimension::Angle
    {
        return Some(quantity.value);
    }
    None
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
    pub(super) fn enter_rotate_center(
        &mut self,
        tool: &mut SketchRotateState,
        center: [f64; 2],
        from_precise: bool,
    ) {
        self.sketch_memory.triad = Some(center);
        tool.blocking_constraints.clear();
        tool.has_shared_points = false;
        tool.remove_constraints = false;
        if !self.sketch_memory.rotate_copy
            && let Ok((blocking, has_shared)) = self.inspect_rotate_constraints(tool)
            && (!blocking.is_empty() || has_shared)
        {
            tool.blocking_constraints = blocking;
            tool.has_shared_points = has_shared;
            let dim = self.sketch_memory.rotate_dim_policy;
            let geom = self.sketch_memory.rotate_geom_policy;
            if geom == GuiSketchRotateGeomPolicy::Never || dim == GuiSketchRotateDimPolicy::Never {
                tool.remove_constraints = false;
                self.enter_rotate_angle_stage(tool, center);
                return;
            }
            if geom == GuiSketchRotateGeomPolicy::Always
                && matches!(
                    dim,
                    GuiSketchRotateDimPolicy::Always | GuiSketchRotateDimPolicy::IfNoEquation
                )
            {
                tool.remove_constraints = true;
                self.enter_rotate_angle_stage(tool, center);
                return;
            }
            tool.stage = RotateStage::ConfirmConstraintRemoval(center);
            self.placement_notice("Rotate: Remove constraints?".into());
            return;
        }
        if from_precise {
            tool.stage = RotateStage::PendingPreciseCenter(center);
            self.placement_notice("Rotate: Select center point".into());
            return;
        }
        self.enter_rotate_angle_stage(tool, center);
    }

    pub(super) fn enter_rotate_angle_stage(
        &mut self,
        tool: &mut SketchRotateState,
        center: [f64; 2],
    ) {
        tool.stage = RotateStage::Angle(center);
        tool.angle_text = "0.00 deg".into();
        tool.angle_selected_all = true;
        tool.angle_revision = tool.angle_revision.wrapping_add(1);
        tool.angle_radians = Some(0.0);
        tool.angle_invalid = false;
        tool.preview = None;
        self.placement_notice("Rotate: Enter angle".into());
    }

    pub(super) fn respond_rotate_constraint_removal(
        &mut self,
        remove: bool,
    ) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Rotate(mut tool)) = self.sketch_tool.take()
        else {
            return Err("rotate constraint removal: expected an active Rotate tool".into());
        };
        let RotateStage::ConfirmConstraintRemoval(center) = tool.stage else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Rotate(tool));
            return Err(format!(
                "rotate constraint removal {remove}: expected confirmation stage"
            ));
        };
        tool.remove_constraints = remove;
        self.enter_rotate_angle_stage(&mut tool, center);
        self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Rotate(tool));
        Ok(true)
    }

    fn inspect_rotate_constraints(
        &self,
        tool: &SketchRotateState,
    ) -> Result<(Vec<SketchConstraintId>, bool), String> {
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
        Ok(blocking_rotate_constraints(geometry, &tool.entities))
    }

    pub(super) fn refresh_rotate_angle_state(&mut self) -> Result<(), String> {
        let Some(crate::sketch_tool::SketchToolState::Rotate(mut tool)) = self.sketch_tool.take()
        else {
            return Ok(());
        };
        let RotateStage::Angle(center) = tool.stage else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Rotate(tool));
            return Ok(());
        };
        let copy = self.sketch_memory.rotate_copy;
        let (radians, invalid) = {
            let session = self
                .files
                .workspace()
                .session(tool.edit.document)
                .map_err(|e| e.to_string())?;
            evaluate_rotate_angle(&session.snapshot().parameters, &tool.angle_text, copy)
        };
        tool.angle_radians = radians;
        tool.angle_invalid = invalid;
        tool.preview = match radians {
            Some(r) if r.abs() > 1e-12 => {
                self.preview_rotate_with_constraints(&tool, center, r).ok()
            }
            _ => None,
        };
        self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Rotate(tool));
        Ok(())
    }

    fn preview_rotate_with_constraints(
        &self,
        tool: &SketchRotateState,
        center: [f64; 2],
        radians: f64,
    ) -> Result<ViewportSketchPreview, String> {
        self.require_move_transaction_clear(tool.edit.document)?;
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|e| e.to_string())?;
        let preview = if self.sketch_memory.rotate_copy {
            session
                .preview_selected_sketch_copy(
                    tool.edit.sketch,
                    &tool.entities,
                    SketchCopyOperation::Rotate { center, radians },
                )
                .map_err(|e| e.to_string())?
        } else if tool.remove_constraints
            && (!tool.blocking_constraints.is_empty() || tool.has_shared_points)
        {
            session
                .preview_sketch_transform_detaching(
                    tool.edit.sketch,
                    &tool.entities,
                    &tool.blocking_constraints,
                    SketchSelectionTransform::Rotate { center, radians },
                )
                .map_err(|e| e.to_string())?
        } else {
            session
                .preview_sketch_transform(
                    tool.edit.sketch,
                    &tool.entities,
                    SketchSelectionTransform::Rotate { center, radians },
                )
                .map_err(|e| e.to_string())?
        };
        Ok(ViewportSketchPreview::Resolved {
            plane: tool.edit.plane,
            geometry: Box::new(preview.geometry),
            members: preview.members,
        })
    }

    pub(super) fn apply_sketch_rotate(&mut self) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Rotate(mut tool)) = self.sketch_tool.take()
        else {
            return Err("rotate apply: expected an active Rotate tool".into());
        };
        let RotateStage::Angle(center) = tool.stage else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Rotate(tool));
            return Ok(false);
        };
        let Some(radians) = tool.angle_radians.filter(|_| !tool.angle_invalid) else {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Rotate(tool));
            return Ok(false);
        };
        let copy = self.sketch_memory.rotate_copy;
        if radians.abs() <= 1e-12 && !copy {
            self.clear_geometric_picks(tool.edit)?;
            self.reset_rotate_to_geometry(&mut tool);
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Rotate(tool));
            return Ok(true);
        }
        if !copy
            && !tool.remove_constraints
            && (!tool.blocking_constraints.is_empty() || tool.has_shared_points)
        {
            tool.stage = RotateStage::ConstrainedRejection;
            tool.preview = None;
            self.placement_notice("Rotate could not be completed".into());
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Rotate(tool));
            return Ok(true);
        }
        let outcome = self.commit_rotate_geometry(&tool, center, radians, copy);
        if let Err(cause) = outcome {
            if !copy {
                tool.stage = RotateStage::ConstrainedRejection;
                tool.preview = None;
                self.placement_notice("Rotate could not be completed".into());
                self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Rotate(tool));
                return Ok(true);
            }
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Rotate(tool));
            return Err(cause);
        }
        let recent = tool.angle_text.trim().to_string();
        if !recent.is_empty() && !self.sketch_memory.rotate_recent_angles.contains(&recent) {
            self.sketch_memory.rotate_recent_angles.insert(0, recent);
            self.sketch_memory.rotate_recent_angles.truncate(5);
        }
        tool.generation = self.capture_sketch_tool_context()?.1;
        self.clear_geometric_picks(tool.edit)?;
        self.reset_rotate_to_geometry(&mut tool);
        self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Rotate(tool));
        Ok(true)
    }

    fn commit_rotate_geometry(
        &mut self,
        tool: &SketchRotateState,
        center: [f64; 2],
        radians: f64,
        copy: bool,
    ) -> Result<(), String> {
        let mut commands = self
            .files
            .commands(tool.edit.document)
            .map_err(|e| e.to_string())?;
        if copy {
            commands
                .copy_selected_sketch_entities_projected(
                    tool.edit.sketch,
                    &tool.entities,
                    SketchCopyOperation::Rotate { center, radians },
                    |result| result,
                )
                .map_err(|e| e.to_string())?;
        } else if tool.remove_constraints
            && (!tool.blocking_constraints.is_empty() || tool.has_shared_points)
        {
            commands
                .transform_sketch_entities_detaching(
                    tool.edit.sketch,
                    &tool.entities,
                    &tool.blocking_constraints,
                    SketchSelectionTransform::Rotate { center, radians },
                )
                .map_err(|e| e.to_string())?;
        } else {
            commands
                .transform_sketch_entities_projected(
                    tool.edit.sketch,
                    &tool.entities,
                    SketchSelectionTransform::Rotate { center, radians },
                    |result| result,
                )
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
