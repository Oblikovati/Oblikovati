// SPDX-License-Identifier: GPL-2.0-only
//! Stretch moves the picked geometry exactly by the distance of the user, and the geometry that is
//! connected to it follows (#4430). A stretch that a dimension or a relation holds is refused.

use super::{
    sketch_drag::{build_drag_targets, collect_projected_anchors},
    sketch_drag_policy::{
        DragEvalContext, MoveRelaxation, certify_move_with_policies, certify_without_dimensions,
        compute_dimension_updates,
    },
    sketch_rotate_dimensions::{changed_dimensions, is_relaxed},
};
use crate::{
    workspace_sketch_commit::{PanelValues, sketch_error},
    workspace_tool_commit::domain_err,
};
use oblikovati_api::types::{SKETCH_MOVE_DIMENSION_NEVER, SketchMoveDimensionPolicy};
use oblikovati_foundation::DomainError;
use oblikovati_part::PartDocument;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchPoint2D, SketchToolSlice};

const STRETCH: &str = "stretch";

/// The place of a dimension in the sketch, its relation, and its parameter.
type DimensionRow = (usize, u64, u64);
/// The stretched sketch, and the new expression of each released dimension by parameter name.
type StretchPlan = (Sketch2D, Vec<(String, String)>);

/// Stretch the picked geometry of `sketch`; returns the picks.
///
/// # Errors
/// Refuses a stretch that does not bring the picks to their targets.
pub(crate) fn stretch(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    (tool, values): (SketchToolSlice, &PanelValues),
    policy: &SketchMoveDimensionPolicy,
) -> Result<Vec<u64>, DomainError> {
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let anchors = collect_projected_anchors(placed);
    let mut freed = placed.geometry().settled(part.parameters(), &anchors);
    let (picks, by) = part.edit_sketches_and_parameters(|_, parameters, ids, _| {
        tool.begin_stretch(values, &mut freed, parameters, ids)
    })?;
    let released = released_dimensions(part, (tool, values), (&freed, &picks), policy)?;
    let (stretched, expressions) = plan_stretch(part, sketch, (&freed, &picks, by), &released)?;
    for (name, expression) in &expressions {
        part.set_parameter_expression(name, expression)?;
    }
    part.replace_sketch_geometry(sketch, stretched)?;
    Ok(picks)
}

/// The dimensions that the stretch changes and that the policy releases. The other dimensions stay,
/// and the geometry at their other end follows.
fn released_dimensions(
    part: &mut PartDocument,
    (tool, values): (SketchToolSlice, &PanelValues),
    (freed, picks): (&Sketch2D, &[u64]),
    policy: &SketchMoveDimensionPolicy,
) -> Result<Vec<DimensionRow>, DomainError> {
    let mut moved = freed.clone();
    part.edit_sketches_and_parameters(|_, parameters, ids, _| {
        tool.edit_sketch(values, &mut moved, parameters, ids, None)
    })?;
    let mut changed = changed_dimensions(part, &moved, picks);
    if *policy == SKETCH_MOVE_DIMENSION_NEVER && !changed.is_empty() {
        return Err(SketchToolSlice::held_stretch(picks));
    }
    changed.retain(|row| is_relaxed(part, &moved, (picks, *row), policy));
    Ok(changed)
}

fn plan_stretch(
    part: &PartDocument,
    sketch: DocumentSketchId,
    (freed, picks, by): (&Sketch2D, &[u64], [f64; 2]),
    released: &[DimensionRow],
) -> Result<StretchPlan, DomainError> {
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let targets = stretch_targets(freed, picks, by)?;
    let ctx = DragEvalContext {
        doc: part,
        geom: freed,
        anchors: &collect_projected_anchors(placed),
        targets: &targets,
        method: STRETCH,
        reach: MoveRelaxation::none().reach,
    };
    reached_plan(&ctx, released).ok_or_else(|| SketchToolSlice::held_stretch(picks))
}

/// The places of the picked points after the stretch.
fn stretch_targets(
    freed: &Sketch2D,
    picks: &[u64],
    by: [f64; 2],
) -> Result<Vec<SketchPoint2D>, DomainError> {
    build_drag_targets(freed, STRETCH, Some(picks), Some(&by))
        .map_err(|cause| domain_err("geometry of Stretch", cause.0))
}

/// The plan that brings each pick to its target.
fn reached_plan(ctx: &DragEvalContext<'_>, released: &[DimensionRow]) -> Option<StretchPlan> {
    let plan = match released {
        [] => hold(ctx),
        _ => relax(ctx, released),
    };
    plan.filter(|(stretched, _)| ctx.reaches_targets(stretched))
}

/// Move with all dimensions at their values.
fn hold(ctx: &DragEvalContext<'_>) -> Option<StretchPlan> {
    let plan = certify_move_with_policies(ctx, &MoveRelaxation::none()).ok()?;
    Some((plan.cert.0, plan.parameter_updates))
}

/// Move without the released dimensions, and give them the measured values. The solver then puts the
/// other geometry at the written values, which have six decimals.
fn relax(ctx: &DragEvalContext<'_>, released: &[DimensionRow]) -> Option<StretchPlan> {
    let free = certify_without_dimensions(ctx, released)?;
    let moved = ctx.geom.with_point_positions_from(&free).ok()?;
    let updates = compute_dimension_updates(ctx.doc, &moved, released, false).ok()?;
    let (parameters, expressions, _) = updates;
    let solved =
        moved.solve_with_grounded_points(&parameters, ctx.anchors, Default::default(), || false);
    Some((solved.ok()?.candidate().clone(), expressions))
}
