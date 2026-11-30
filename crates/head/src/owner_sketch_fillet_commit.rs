// SPDX-License-Identifier: GPL-2.0-only
//! Geometry, radius dimension, and equal-constraint creation for 2D Sketch Fillet.
#[path = "owner_sketch_fillet_target.rs"]
mod target;

use super::super::*;
use super::SketchFilletState;
use crate::HeadSketchEdit;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::{
        DocumentSnapshot, RecipeReservations, SketchArcLineFilletCreation, SketchCornerCreation,
        SketchDimensionCreation, SketchTFilletCreation,
    },
    quantity::{Dimension, Quantity},
    sketch::{
        MeasuredDimensionOperands, SketchCornerSize, SketchDimensionalConstraintCreation,
        SketchEntityId,
    },
};
use target::{FilletTarget, matching_line_ends, resolve_fillet_target};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn sketch_fillet_curve_supported(
        &self,
        edit: HeadSketchEdit,
        entity: SketchEntityId,
    ) -> Result<bool, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        Ok(geometry.line(entity).is_ok() || geometry.arc(entity).is_ok())
    }

    pub(super) fn sketch_fillet_corner_at_point(
        &self,
        edit: HeadSketchEdit,
        point_id: SketchEntityId,
    ) -> Result<Option<[SketchEntityId; 2]>, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let mut incident = Vec::new();
        for line in geometry.lines() {
            if line
                .endpoints
                .iter()
                .any(|&ep| geometry.points_coincident(ep, point_id).unwrap_or(false))
            {
                incident.push(line.id);
            }
        }
        if incident.len() == 2 {
            Ok(Some([incident[0], incident[1]]))
        } else {
            Ok(None)
        }
    }

    pub(super) fn commit_sketch_fillet_lines(
        &mut self,
        tool: &mut SketchFilletState,
        lines: [SketchEntityId; 2],
    ) -> Result<bool, String> {
        let target = {
            let session = self
                .files
                .workspace()
                .session(tool.edit.document)
                .map_err(|cause| cause.to_string())?;
            let geometry = session
                .snapshot()
                .sketches
                .get(tool.edit.sketch)
                .map_err(|cause| cause.to_string())?
                .geometry();
            let ends = matching_line_ends(geometry, lines)?
                .ok_or_else(|| "Selected lines must meet at a corner".to_string())?;
            FilletTarget::LineCorner { lines, ends }
        };
        self.commit_sketch_fillet_target(tool, target)
    }

    pub(super) fn commit_sketch_fillet_pair(
        &mut self,
        tool: &mut SketchFilletState,
        first: (SketchEntityId, [f64; 2]),
        second: (SketchEntityId, [f64; 2]),
    ) -> Result<bool, String> {
        let target = {
            let session = self
                .files
                .workspace()
                .session(tool.edit.document)
                .map_err(|cause| cause.to_string())?;
            let geometry = session
                .snapshot()
                .sketches
                .get(tool.edit.sketch)
                .map_err(|cause| cause.to_string())?
                .geometry();
            resolve_fillet_target(geometry, first, second)?
        };
        self.commit_sketch_fillet_target(tool, target)
    }

    fn commit_sketch_fillet_target(
        &mut self,
        tool: &mut SketchFilletState,
        target: FilletTarget,
    ) -> Result<bool, String> {
        let cfg = self.sketch_memory.fillet.clone();
        let edit = tool.edit;
        let (radius_cm, normalized_expr, formatted_history, bound, existing_first_arc) = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|cause| cause.to_string())?;
            let snapshot = session.snapshot();
            let radius_cm = evaluate_length_positive(snapshot, &cfg.radius)
                .ok_or_else(|| "Fillet radius must be a positive length".to_string())?;
            let normalized_expr = normalize_length_expr(snapshot, &cfg.radius);
            let formatted_history = format_fillet_length(snapshot, radius_cm);
            let policy = oblikovati_model::sketch::SketchConstructionPolicy::default()
                .in_working_units(snapshot.parameters.units().working_scale())
                .map_err(|cause| cause.to_string())?;
            let geometry = snapshot
                .sketches
                .get(edit.sketch)
                .map_err(|cause| cause.to_string())?
                .geometry();
            let first_arc = tool
                .invocation_first_arc
                .filter(|id| geometry.arc(*id).is_ok());
            (
                radius_cm,
                normalized_expr,
                formatted_history,
                policy.maximum_point_residual,
                first_arc,
            )
        };
        let construction = self.sketch_formats.construction;
        let constructor = self.sketch_construction;
        let independent = cfg.independent_radii;
        let is_line_corner = matches!(target, FilletTarget::LineCorner { .. });
        let created_arc = self
            .files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Create sketch fillet", |snapshot, ids| {
                let arc_id = match target {
                    FilletTarget::LineCorner { lines, ends } => {
                        let input = SketchCornerCreation {
                            lines,
                            ends,
                            size: SketchCornerSize::Fillet(radius_cm),
                            construction,
                        };
                        snapshot
                            .create_sketch_corner(edit.sketch, &input, &constructor, bound, ids)
                            .map_err(|cause| cause.to_string())?
                            .entity
                    }
                    FilletTarget::TJunction {
                        through_line,
                        stem_line,
                        stem_end,
                        side_point,
                    } => {
                        let input = SketchTFilletCreation {
                            through_line,
                            stem_line,
                            stem_end,
                            side_point,
                            radius: radius_cm,
                            construction,
                        };
                        snapshot
                            .create_sketch_t_fillet(edit.sketch, &input, &constructor, bound, ids)
                            .map_err(|cause| cause.to_string())?
                            .entity
                    }
                    FilletTarget::ArcLine {
                        arc,
                        arc_end,
                        line,
                        line_end,
                    } => {
                        let input = SketchArcLineFilletCreation {
                            arc,
                            arc_end,
                            line,
                            line_end,
                            radius: radius_cm,
                            construction,
                        };
                        snapshot
                            .create_sketch_arc_line_fillet(edit.sketch, &input, ids)
                            .map_err(|cause| cause.to_string())?
                            .entity
                    }
                };
                if !independent && let Some(first_arc) = existing_first_arc {
                    snapshot
                        .add_sketch_equal_radius(edit.sketch, arc_id, [first_arc, arc_id], ids)
                        .map_err(|cause| cause.to_string())?;
                } else {
                    add_fillet_radius_dimension(
                        snapshot,
                        edit.sketch,
                        arc_id,
                        normalized_expr,
                        is_line_corner,
                        ids,
                    )?;
                }
                Ok::<_, String>(arc_id)
            })
            .map_err(|cause| cause.to_string())?;
        if !independent && tool.invocation_first_arc.is_none() {
            tool.invocation_first_arc = Some(created_arc);
        }
        self.sketch_memory.fillet.radius = formatted_history.clone();
        self.sketch_memory.fillet.record_radius(&formatted_history);
        tool.generation = self.capture_sketch_tool_context()?.1;
        self.sketch_fillet_prompt(false);
        Ok(true)
    }
}

pub(super) fn evaluate_length_positive(snapshot: &DocumentSnapshot, expr: &str) -> Option<f64> {
    let q = snapshot
        .parameters
        .evaluate_scalar_expression(expr.trim(), Dimension::Length)
        .ok()?;
    (q.value.is_finite() && q.value > 0.0).then_some(q.value)
}

fn normalize_length_expr(snapshot: &DocumentSnapshot, raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.parse::<f64>().is_ok() {
        let unit = snapshot
            .parameters
            .units()
            .preferred_name(Dimension::Length);
        format!("{trimmed} {unit}")
    } else {
        trimmed.to_string()
    }
}

fn format_fillet_length(snapshot: &DocumentSnapshot, value_cm: f64) -> String {
    let units = snapshot.parameters.units();
    let display = units.to_preferred(Quantity::new(value_cm, Dimension::Length));
    let unit = units.preferred_name(Dimension::Length);
    format!("{display:.3} {unit}")
}

fn add_fillet_radius_dimension(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    arc_id: SketchEntityId,
    expression: String,
    own_corner: bool,
    ids: &mut RecipeReservations<'_>,
) -> Result<(), String> {
    let text_point = radius_label_point(snapshot, sketch, arc_id)?;
    let created = snapshot
        .create_sketch_dimension(
            sketch,
            &SketchDimensionCreation {
                operands: SketchDimensionalConstraintCreation::Measured(
                    MeasuredDimensionOperands::Radius { curve: arc_id },
                ),
                expression,
                reference: false,
                text_point: Some(text_point),
            },
            Default::default(),
            ids,
        )
        .map_err(|cause| cause.to_string())?;
    if own_corner {
        snapshot
            .own_corner_relation(sketch, arc_id, created.constraint)
            .map_err(|cause| cause.to_string())?;
    }
    Ok(())
}

fn radius_label_point(
    snapshot: &DocumentSnapshot,
    sketch: DocumentSketchId,
    arc_id: SketchEntityId,
) -> Result<[f64; 2], String> {
    let geometry = snapshot
        .sketches
        .get(sketch)
        .map_err(|cause| cause.to_string())?
        .geometry();
    let arc = geometry.arc(arc_id).map_err(|cause| cause.to_string())?;
    let c = geometry
        .point(arc.center)
        .map_err(|cause| cause.to_string())?
        .position;
    let s = geometry
        .point(arc.start)
        .map_err(|cause| cause.to_string())?
        .position;
    let e = geometry
        .point(arc.end)
        .map_err(|cause| cause.to_string())?
        .position;
    let r = (s[0] - c[0]).hypot(s[1] - c[1]).max(1e-6);
    let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
    let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
    let span = if arc.counter_clockwise {
        (a1 - a0).rem_euclid(std::f64::consts::TAU)
    } else {
        (a0 - a1).rem_euclid(std::f64::consts::TAU)
    };
    let mid = if arc.counter_clockwise {
        a0 + 0.5 * span
    } else {
        a0 - 0.5 * span
    };
    let offset = r + (0.25 * r).clamp(0.15, 0.5);
    Ok([c[0] + offset * mid.cos(), c[1] + offset * mid.sin()])
}
