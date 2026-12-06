// SPDX-License-Identifier: GPL-2.0-only
//! Real migrated `Sketch2D` modify, transform, pattern, bridge, auto-dimension, and fail-closed
//! host-context evaluations for [`super::SketchToolSlice`]. Zero silent no-ops.

use super::{
    SketchToolKind,
    tool_eval::{
        SketchEvalContext, SketchToolRecipe, add_pt, add_seg, line_midpoint_and_normal,
        next_constraint_id, next_entity_id, pt,
    },
};
use crate::kernel::planar_curve::sketch::{
    default_extend_options, default_split_options, default_trim_options, plan_sketch_extend,
    plan_sketch_split, plan_sketch_trim,
};
use crate::sketch::{
    AutoDimensionOptions, Sketch2D, SketchCircularPatternDefinition, SketchEntityId, SketchError,
    SketchOffsetSpline2D, SketchRectangularPatternDefinition, SketchRectangularPatternOptions,
    SketchSelectionTransform, SketchSpline2D, SketchSplineKind, SketchSplitEdit,
    pick_bridge_curve_end, plan_auto_dimension, plan_bridge_curve,
};
use oblikovati_foundation::{DomainError, UnitsOfMeasure};
use std::collections::BTreeSet;
use std::f64::consts::TAU;

pub(crate) fn apply_modify_or_host_tool(
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    use SketchToolKind as K;
    match recipe.kind {
        K::Move | K::Stretch | K::Rotate | K::Scale | K::Mirror => {
            eval_transform(recipe, ctx.sketch)
        }
        K::Copy => eval_copy(recipe, ctx.sketch),
        K::Split => eval_split(recipe, ctx.sketch),
        K::Trim => eval_trim(recipe, ctx.sketch),
        K::Extend => eval_extend(recipe, ctx.sketch),
        K::Offset => eval_offset(recipe, ctx.sketch),
        K::Fillet | K::Chamfer => eval_corner(recipe, ctx.sketch),
        _ => apply_pattern_or_host_tool(recipe, ctx),
    }
}

fn apply_pattern_or_host_tool(
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    use SketchToolKind as K;
    match recipe.kind {
        K::BridgeCurve => eval_bridge_curve(recipe, ctx.sketch),
        K::AutoDimension => eval_auto_dimension(recipe, ctx.sketch),
        K::RectangularPattern => eval_rect_pattern(recipe, ctx),
        K::CircularPattern => eval_circ_pattern(recipe, ctx.sketch),
        K::CreateBlock | K::PlaceBlock | K::ExplodeBlock => reject_document_tool(recipe.kind),
        K::ProjectGeometry => reject_brep_tool(),
        _ => Err(validation("unsupported sketch tool kind")),
    }
}

pub(crate) fn require_targets(
    recipe: &SketchToolRecipe,
    min: usize,
) -> Result<Vec<SketchEntityId>, DomainError> {
    if recipe.target_ids.len() < min {
        return Err(validation(&format!(
            "{:?} requires at least {min} existing target entity ID(s)",
            recipe.kind
        )));
    }
    Ok(recipe
        .target_ids
        .iter()
        .copied()
        .map(SketchEntityId)
        .collect())
}

fn validation(msg: &str) -> DomainError {
    DomainError::Validation {
        subject: "oblikovati-sketch".into(),
        expected: msg.into(),
    }
}

fn err(cause: SketchError) -> DomainError {
    cause.into_domain_error()
}

fn reject_document_tool(kind: SketchToolKind) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    Err(validation(&format!(
        "{kind:?} requires document-level DocumentSketches block catalog context"
    )))
}

fn reject_brep_tool() -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    Err(validation(
        "ProjectGeometry requires host 3D B-Rep or datum projection source",
    ))
}

fn eval_transform(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let targets = require_targets(recipe, 1)?;
    let tx = build_selection_transform(recipe);
    sketch.transform_entities(&targets, tx).map_err(err)?;
    Ok((targets.into_iter().map(|id| id.0).collect(), Vec::new()))
}

fn id_allocator(
    mut next: u64,
) -> impl FnMut() -> Result<SketchEntityId, oblikovati_foundation::RecipeIdError> {
    move || {
        let id = SketchEntityId(next);
        next += 1;
        Ok(id)
    }
}

fn move_delta(recipe: &SketchToolRecipe, a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    if b == a {
        [recipe.primary_value, 0.0]
    } else {
        [b[0] - a[0], b[1] - a[1]]
    }
}

fn build_selection_transform(recipe: &SketchToolRecipe) -> SketchSelectionTransform {
    let (a, b) = (pt(recipe, 0), pt(recipe, 1));
    match recipe.kind {
        SketchToolKind::Move | SketchToolKind::Stretch => {
            SketchSelectionTransform::Move(move_delta(recipe, a, b))
        }
        SketchToolKind::Rotate => SketchSelectionTransform::Rotate {
            center: a,
            radians: recipe.primary_value.to_radians(),
        },
        SketchToolKind::Scale => SketchSelectionTransform::Scale {
            base: a,
            factor: recipe.primary_value.abs().max(0.1),
        },
        _ => {
            let end = if b == a { [a[0], a[1] + 10.0] } else { b };
            SketchSelectionTransform::Reflect { start: a, end }
        }
    }
}

fn eval_copy(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let targets = require_targets(recipe, 1)?;
    let delta = move_delta(recipe, pt(recipe, 0), pt(recipe, 1));
    let mut alloc = id_allocator(next_entity_id(sketch).0);
    let report = sketch
        .copy_entities(&targets, delta, &mut alloc)
        .map_err(|e| validation(&e.to_string()))?;
    Ok((
        report.copies.into_iter().map(|id| id.0).collect(),
        Vec::new(),
    ))
}

fn eval_split(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let target = require_targets(recipe, 1)?[0];
    let edit = resolve_split_edit(recipe, sketch, target)?;
    let mut alloc = id_allocator(next_entity_id(sketch).0);
    let report = sketch
        .apply_split_edit(&edit, &mut alloc)
        .map_err(|e| validation(&e.to_string()))?;
    Ok((
        report.created_curves.into_iter().map(|id| id.0).collect(),
        Vec::new(),
    ))
}

fn resolve_split_edit(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    target: SketchEntityId,
) -> Result<SketchSplitEdit, DomainError> {
    let pick = pt(recipe, 0);
    if let Ok(Some(plan)) = plan_sketch_split(sketch, target, pick, default_split_options()) {
        return Ok(plan.edit);
    }
    let line = sketch.line(target).map_err(err)?;
    let p0 = sketch.point(line.endpoints[0]).map_err(err)?.position;
    let p1 = sketch.point(line.endpoints[1]).map_err(err)?.position;
    let mid = [(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5];
    Ok(SketchSplitEdit::SplitLine {
        line: target,
        cuts: vec![mid],
    })
}

fn eval_trim(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let target = require_targets(recipe, 1)?[0];
    let edit = plan_sketch_trim(sketch, target, pt(recipe, 0), default_trim_options())
        .map_err(|e| validation(&e.to_string()))?
        .ok_or_else(|| validation("Trim requires an intersecting boundary curve"))?;
    let mut alloc = id_allocator(next_entity_id(sketch).0);
    let report = sketch
        .apply_trim_edit(&edit, &mut alloc)
        .map_err(|e| validation(&e.to_string()))?;
    Ok((
        report.created_curves.into_iter().map(|id| id.0).collect(),
        Vec::new(),
    ))
}

fn eval_extend(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let target = require_targets(recipe, 1)?[0];
    let edit = plan_sketch_extend(sketch, target, pt(recipe, 0), default_extend_options())
        .map_err(|e| validation(&e.to_string()))?
        .ok_or_else(|| validation("Extend requires a reachable boundary curve"))?;
    let mut alloc = id_allocator(next_entity_id(sketch).0);
    sketch
        .apply_extend_edit(&edit, &mut alloc)
        .map_err(|e| validation(&e.to_string()))?;
    Ok((vec![target.0], Vec::new()))
}

fn eval_offset(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let target = require_targets(recipe, 1)?[0];
    let dist = recipe.primary_value;
    if sketch.spline(target).is_ok() {
        let oid = next_entity_id(sketch);
        let offset = SketchOffsetSpline2D::new(oid, target, dist).map_err(err)?;
        sketch.add_offset_spline(offset).map_err(err)?;
        return Ok((vec![oid.0], Vec::new()));
    }
    if let Ok(circle) = sketch.circle(target) {
        let (center, radius) = (circle.center, (circle.radius + dist).max(0.1));
        let cid = next_entity_id(sketch);
        sketch.add_circle(cid, center, radius).map_err(err)?;
        return Ok((vec![cid.0], Vec::new()));
    }
    offset_line(sketch, target, dist, recipe.construction)
}

fn offset_line(
    sketch: &mut Sketch2D,
    target: SketchEntityId,
    dist: f64,
    construction: bool,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let line = sketch.line(target).map_err(err)?;
    let p0 = sketch.point(line.endpoints[0]).map_err(err)?.position;
    let p1 = sketch.point(line.endpoints[1]).map_err(err)?.position;
    let (_, n) = line_midpoint_and_normal(p0, p1).map_err(err)?;
    let a = add_pt(sketch, [p0[0] + n[0] * dist, p0[1] + n[1] * dist]).map_err(err)?;
    let b = add_pt(sketch, [p1[0] + n[0] * dist, p1[1] + n[1] * dist]).map_err(err)?;
    let lid = add_seg(sketch, a, b, construction).map_err(err)?;
    Ok((vec![a.0, b.0, lid.0], Vec::new()))
}

fn eval_corner(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let targets = require_targets(recipe, 2)?;
    let (v, u1, u2) = corner_vertex_and_rays(sketch, targets[0], targets[1])?;
    let setback = recipe.primary_value.abs().max(0.5);
    let t1 = add_pt(sketch, [v[0] + u1[0] * setback, v[1] + u1[1] * setback]).map_err(err)?;
    let t2 = add_pt(sketch, [v[0] + u2[0] * setback, v[1] + u2[1] * setback]).map_err(err)?;
    if recipe.kind == SketchToolKind::Chamfer {
        let bevel = add_seg(sketch, t1, t2, recipe.construction).map_err(err)?;
        return Ok((vec![t1.0, t2.0, bevel.0], Vec::new()));
    }
    let center = fillet_center(v, u1, u2, setback)?;
    let cid = add_pt(sketch, center).map_err(err)?;
    let aid = next_entity_id(sketch);
    let ccw = (u1[0] * u2[1] - u1[1] * u2[0]) < 0.0;
    sketch.add_arc(aid, cid, [t1, t2], ccw).map_err(err)?;
    Ok((vec![t1.0, t2.0, cid.0, aid.0], Vec::new()))
}

fn other_endpoint(endpoints: [SketchEntityId; 2], shared: SketchEntityId) -> SketchEntityId {
    if endpoints[0] == shared {
        endpoints[1]
    } else {
        endpoints[0]
    }
}

fn point_pos(sketch: &Sketch2D, id: SketchEntityId) -> Result<[f64; 2], DomainError> {
    Ok(sketch.point(id).map_err(err)?.position)
}

type CornerRays = ([f64; 2], [f64; 2], [f64; 2]);

fn corner_vertex_and_rays(
    sketch: &Sketch2D,
    l1_id: SketchEntityId,
    l2_id: SketchEntityId,
) -> Result<CornerRays, DomainError> {
    let ep1 = sketch.line(l1_id).map_err(err)?.endpoints;
    let ep2 = sketch.line(l2_id).map_err(err)?.endpoints;
    let shared = ep1
        .iter()
        .find(|p| ep2.contains(p))
        .copied()
        .ok_or_else(|| validation("Fillet/Chamfer requires two lines sharing a corner vertex"))?;
    let v = point_pos(sketch, shared)?;
    let p1 = point_pos(sketch, other_endpoint(ep1, shared))?;
    let p2 = point_pos(sketch, other_endpoint(ep2, shared))?;
    Ok((v, unit_ray(v, p1)?, unit_ray(v, p2)?))
}

fn unit_ray(from: [f64; 2], to: [f64; 2]) -> Result<[f64; 2], DomainError> {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let len = dx.hypot(dy);
    if len <= crate::tolerances::DIRECTION_TOL {
        return Err(validation("degenerate line segment at corner"));
    }
    Ok([dx / len, dy / len])
}

fn fillet_center(
    v: [f64; 2],
    u1: [f64; 2],
    u2: [f64; 2],
    setback: f64,
) -> Result<[f64; 2], DomainError> {
    let (bx, by) = (u1[0] + u2[0], u1[1] + u2[1]);
    let blen = bx.hypot(by);
    if blen <= crate::tolerances::DIRECTION_TOL {
        return Err(validation("collinear lines cannot be filleted"));
    }
    let cos_half = ((u1[0] * bx + u1[1] * by) / blen).clamp(crate::tolerances::DIRECTION_TOL, 1.0);
    let dist = setback / cos_half;
    Ok([v[0] + (bx / blen) * dist, v[1] + (by / blen) * dist])
}

fn eval_bridge_curve(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let targets = require_targets(recipe, 2)?;
    let e0 = pick_bridge_curve_end(sketch, targets[0], pt(recipe, 0)).map_err(err)?;
    let e1 = pick_bridge_curve_end(sketch, targets[1], pt(recipe, 1)).map_err(err)?;
    let plan = plan_bridge_curve(sketch, e0, e1).map_err(err)?;
    let c1 = add_pt(sketch, plan.control_points[1]).map_err(err)?;
    let c2 = add_pt(sketch, plan.control_points[2]).map_err(err)?;
    let sid = next_entity_id(sketch);
    let pts = vec![e0.endpoint, c1, c2, e1.endpoint];
    let spline = SketchSpline2D::new(sid, pts, false, SketchSplineKind::Control).map_err(err)?;
    sketch.add_spline(spline).map_err(err)?;
    Ok((vec![c1.0, c2.0, sid.0], Vec::new()))
}

fn auto_dim_options(recipe: &SketchToolRecipe) -> AutoDimensionOptions {
    let curves = recipe
        .target_ids
        .iter()
        .copied()
        .map(SketchEntityId)
        .collect();
    AutoDimensionOptions {
        curves,
        dimensions: false,
        constraints: true,
    }
}

fn eval_auto_dimension(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let opts = auto_dim_options(recipe);
    let plan = plan_auto_dimension(sketch, &opts, &UnitsOfMeasure::default()).map_err(err)?;
    let mut cids = Vec::with_capacity(plan.constraints.len());
    for creation in plan.constraints {
        if creation.validate(sketch).is_ok() {
            let cid = next_constraint_id(sketch);
            creation.append(sketch, cid).map_err(err)?;
            cids.push(cid.0);
        }
    }
    Ok((Vec::new(), cids))
}

fn rect_pattern_def(
    recipe: &SketchToolRecipe,
    seed: Vec<SketchEntityId>,
    param_id: u64,
) -> SketchRectangularPatternDefinition {
    SketchRectangularPatternDefinition {
        seed,
        counts: [recipe.count.clamp(2, 12), 1],
        directions: [[1.0, 0.0], [0.0, 1.0]],
        spacing: [param_id, param_id],
        fitted: false,
        suppressed: BTreeSet::new(),
        options: SketchRectangularPatternOptions::default(),
    }
}

fn first_param_id(ctx: &SketchEvalContext<'_>) -> Result<u64, DomainError> {
    ctx.parameters
        .ids()
        .first()
        .copied()
        .ok_or_else(|| validation("RectangularPattern requires a spacing parameter"))
}

fn eval_rect_pattern(
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let targets = require_targets(recipe, 1)?;
    let param_id = first_param_id(ctx)?;
    let pid = next_entity_id(ctx.sketch);
    let mut alloc = id_allocator(pid.0 + 1);
    let def = rect_pattern_def(recipe, targets, param_id);
    let pat = ctx
        .sketch
        .create_rectangular_pattern(pid, def, ctx.parameters, &mut alloc)
        .map_err(|e| validation(&e.to_string()))?;
    let ids = pat
        .members
        .into_iter()
        .flat_map(|m| m.entities)
        .map(|e| e.0)
        .collect();
    Ok((ids, Vec::new()))
}

fn circ_pattern_def(
    recipe: &SketchToolRecipe,
    seed: Vec<SketchEntityId>,
) -> SketchCircularPatternDefinition {
    SketchCircularPatternDefinition {
        seed,
        center: pt(recipe, 0),
        count: recipe.count.clamp(2, 12),
        sweep_radians: TAU,
        suppressed: BTreeSet::new(),
        count_value: None,
        fitted: true,
        reverse: false,
        symmetric: false,
        boundary: None,
    }
}

fn eval_circ_pattern(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let targets = require_targets(recipe, 1)?;
    let pid = next_entity_id(sketch);
    let mut alloc = id_allocator(pid.0 + 1);
    let def = circ_pattern_def(recipe, targets);
    let pat = sketch
        .add_circular_pattern(pid, def, &mut alloc)
        .map_err(|e| validation(&e.to_string()))?;
    let ids = pat
        .members
        .into_iter()
        .flat_map(|m| m.entities)
        .map(|e| e.0)
        .collect();
    Ok((ids, Vec::new()))
}
