// SPDX-License-Identifier: GPL-2.0-only
//! Typed `SketchToolRecipe` and real production `Sketch2D` evaluation for all 45 2D sketch tools.

use super::{SketchToolKind, tool_eval_ops};
use crate::kernel::planar_curve::{CircumcircleOptions, construct_planar_circumcircle};
use crate::sketch::{
    LineContactSide, PlanarConstraint, Sketch2D, SketchConstraintId, SketchCurveFormat,
    SketchEllipse2D, SketchEntityId, SketchError, SketchPathMember, SketchSlotLayout,
    SketchSlotPlacement, SketchSpline2D, SketchSplineKind, SketchText2D,
};
use oblikovati_api::types::{SPLINE_FIT_SMOOTH, SketchTextStyle};
use oblikovati_foundation::{DomainError, FeatureId};
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
use serde::{Deserialize, Serialize};
use std::f64::consts::{FRAC_PI_2, TAU};

/// Mutable context passed into sketch vertical-slice `FeatureSlice::evaluate`.
pub struct SketchEvalContext<'a> {
    pub sketch: &'a mut Sketch2D,
    pub parameters: &'a ParameterSheet,
}

/// Output produced by evaluating one sketch tool or constraint vertical slice on [`Sketch2D`].
#[derive(Clone, Debug, PartialEq)]
pub struct SketchEvalOutput {
    pub feature_id: FeatureId,
    pub created_entity_ids: Vec<u64>,
    pub created_constraint_ids: Vec<u64>,
    pub converged: bool,
    pub degrees_of_freedom: usize,
}

/// Typed authored recipe for one [`SketchToolKind`] vertical slice.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SketchToolRecipe {
    pub kind: SketchToolKind,
    pub points: Vec<[f64; 2]>,
    #[serde(default)]
    pub target_ids: Vec<u64>,
    pub primary_value: f64,
    pub secondary_value: f64,
    pub count: u32,
    pub construction: bool,
    pub text: String,
}

impl SketchToolRecipe {
    /// Deterministic default recipe for one tool kind.
    pub fn default_for(kind: SketchToolKind) -> Self {
        Self {
            kind,
            points: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]],
            target_ids: Vec::new(),
            primary_value: 5.0,
            secondary_value: 3.0,
            count: 6,
            construction: false,
            text: "Oblikovati".into(),
        }
    }
}

pub(crate) fn evaluate_tool_recipe(
    feature_id: FeatureId,
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<SketchEvalOutput, DomainError> {
    let ids = apply_tool(recipe, ctx)?;
    solve_sketch_output(feature_id, ctx, ids)
}

pub(crate) fn solve_sketch_output(
    feature_id: FeatureId,
    ctx: &mut SketchEvalContext<'_>,
    (created_entity_ids, created_constraint_ids): (Vec<u64>, Vec<u64>),
) -> Result<SketchEvalOutput, DomainError> {
    let out = ctx
        .sketch
        .solve(ctx.parameters, SolveOptions::default(), || false)
        .map_err(SketchError::into_domain_error)?;
    let converged = out.numerical().termination == SolveTermination::Converged;
    let degrees_of_freedom = out.numerical().structure.degrees_of_freedom;
    *ctx.sketch = out.into_candidate();
    Ok(SketchEvalOutput {
        feature_id,
        created_entity_ids,
        created_constraint_ids,
        converged,
        degrees_of_freedom,
    })
}

pub(crate) fn next_entity_id(sketch: &Sketch2D) -> SketchEntityId {
    let max_id = sketch.entity_ids().iter().map(|id| id.0).max().unwrap_or(0);
    SketchEntityId(max_id + 1)
}

pub(crate) fn next_constraint_id(sketch: &Sketch2D) -> SketchConstraintId {
    let max_id = sketch
        .constraints()
        .iter()
        .map(|c| c.id.0)
        .max()
        .unwrap_or(0);
    SketchConstraintId(max_id + 1)
}

pub(crate) fn add_pt(sketch: &mut Sketch2D, pos: [f64; 2]) -> Result<SketchEntityId, SketchError> {
    let id = next_entity_id(sketch);
    sketch.add_point(id, pos)?;
    Ok(id)
}

pub(crate) fn add_seg(
    sketch: &mut Sketch2D,
    a: SketchEntityId,
    b: SketchEntityId,
    construction: bool,
) -> Result<SketchEntityId, SketchError> {
    let id = next_entity_id(sketch);
    sketch.add_line(id, [a, b])?;
    if construction {
        sketch.set_curve_construction(&[id], true)?;
    }
    Ok(id)
}

pub(crate) fn pt(recipe: &SketchToolRecipe, idx: usize) -> [f64; 2] {
    recipe
        .points
        .get(idx)
        .copied()
        .unwrap_or([idx as f64 * 10.0, 0.0])
}

fn apply_tool(
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    use SketchToolKind as K;
    let r = match recipe.kind {
        K::Line | K::Centerline => eval_line(recipe, ctx.sketch),
        K::MidpointLine => eval_midpoint_line(recipe, ctx.sketch),
        K::Rectangle
        | K::CenterRectangle
        | K::ThreePointRectangle
        | K::ThreePointCenterRectangle => eval_rectangle(recipe, ctx.sketch),
        K::Circle | K::ThreePointCircle => eval_circle(recipe, ctx.sketch),
        K::TangentCircle => return eval_tangent_circle(recipe, ctx.sketch),
        K::ThreePointArc | K::CenterPointArc | K::TangentArc => eval_arc(recipe, ctx.sketch),
        K::Point => Ok(vec![add_pt(ctx.sketch, pt(recipe, 0)).map_err(err)?.0]),
        _ => return apply_extended_tool(recipe, ctx),
    };
    r.map(|e| (e, Vec::new())).map_err(err)
}

fn apply_extended_tool(
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    use SketchToolKind as K;
    let r = match recipe.kind {
        K::Ellipse => eval_ellipse(recipe, ctx.sketch),
        K::Polygon => eval_polygon(recipe, ctx.sketch),
        K::StraightSlot
        | K::SlotOverall
        | K::SlotCenterPoint
        | K::ArcSlot
        | K::SlotCenterPointArc => eval_slot(recipe, ctx.sketch),
        K::Spline | K::SplineControlVertex => eval_spline(recipe, ctx.sketch),
        K::Text => eval_text(recipe, ctx.sketch),
        K::Construction => eval_toggle_construction(recipe, ctx.sketch),
        _ => return tool_eval_ops::apply_modify_or_host_tool(recipe, ctx),
    };
    r.map(|e| (e, Vec::new())).map_err(err)
}

fn err(cause: SketchError) -> DomainError {
    cause.into_domain_error()
}

fn eval_line(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let p0 = add_pt(sketch, pt(recipe, 0))?;
    let p1 = add_pt(sketch, pt(recipe, 1))?;
    let line = add_seg(sketch, p0, p1, recipe.construction)?;
    if recipe.kind == SketchToolKind::Centerline {
        sketch.toggle_curve_format(&[line], SketchCurveFormat::Centerline)?;
    }
    Ok(vec![p0.0, p1.0, line.0])
}

fn eval_midpoint_line(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<Vec<u64>, SketchError> {
    let (mid, end) = (pt(recipe, 0), pt(recipe, 1));
    let (dx, dy) = (end[0] - mid[0], end[1] - mid[1]);
    let p0 = add_pt(sketch, [mid[0] - dx, mid[1] - dy])?;
    let p1 = add_pt(sketch, [mid[0] + dx, mid[1] + dy])?;
    let line = add_seg(sketch, p0, p1, recipe.construction)?;
    Ok(vec![p0.0, p1.0, line.0])
}

fn eval_rectangle(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<Vec<u64>, SketchError> {
    let (o, b) = rectangle_bounds(recipe);
    let coords = [o, [b[0], o[1]], b, [o[0], b[1]]];
    let mut p = Vec::with_capacity(4);
    for c in coords {
        p.push(add_pt(sketch, c)?);
    }
    let mut ids = Vec::with_capacity(4);
    for i in 0..4 {
        ids.push(add_seg(sketch, p[i], p[(i + 1) % 4], recipe.construction)?.0);
    }
    Ok(ids)
}

fn rectangle_bounds(recipe: &SketchToolRecipe) -> ([f64; 2], [f64; 2]) {
    let a = pt(recipe, 0);
    let (dx, dy) = (
        recipe.primary_value.abs().max(1.0),
        recipe.secondary_value.abs().max(1.0),
    );
    let centered = matches!(
        recipe.kind,
        SketchToolKind::CenterRectangle | SketchToolKind::ThreePointCenterRectangle
    );
    let o = if centered { [a[0] - dx, a[1] - dy] } else { a };
    (o, [a[0] + dx, a[1] + dy])
}

fn eval_circle(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let (center_pos, radius) = circle_spec(recipe)?;
    let center = add_pt(sketch, center_pos)?;
    let cid = next_entity_id(sketch);
    sketch.add_circle(cid, center, radius)?;
    if recipe.construction {
        sketch.set_curve_construction(&[cid], true)?;
    }
    Ok(vec![center.0, cid.0])
}

fn circle_spec(recipe: &SketchToolRecipe) -> Result<([f64; 2], f64), SketchError> {
    if recipe.kind == SketchToolKind::ThreePointCircle && recipe.points.len() >= 3 {
        let pts = [recipe.points[0], recipe.points[1], recipe.points[2]];
        let opts = CircumcircleOptions {
            maximum_point_residual: crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
        };
        let cc = construct_planar_circumcircle(pts, opts)
            .map_err(|e| SketchError::Definition(e.to_string()))?;
        return Ok((cc.center, cc.radius));
    }
    Ok((pt(recipe, 0), recipe.primary_value))
}

fn eval_tangent_circle(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<(Vec<u64>, Vec<u64>), DomainError> {
    let target = tool_eval_ops::require_targets(recipe, 1)?[0];
    let (mid, normal) = line_frame(sketch, target).map_err(err)?;
    let r = recipe.primary_value.abs().max(0.5);
    let center = add_pt(sketch, [mid[0] + normal[0] * r, mid[1] + normal[1] * r]).map_err(err)?;
    let cid = next_entity_id(sketch);
    sketch.add_circle(cid, center, r).map_err(err)?;
    let rel_id = next_constraint_id(sketch);
    let rel = PlanarConstraint::LineTangent {
        line: target,
        curve: cid,
        side: LineContactSide::Left,
    };
    sketch.add_constraint(rel_id, rel).map_err(err)?;
    Ok((vec![center.0, cid.0], vec![rel_id.0]))
}

fn line_frame(sketch: &Sketch2D, id: SketchEntityId) -> Result<([f64; 2], [f64; 2]), SketchError> {
    let line = sketch.line(id)?;
    let p0 = sketch.point(line.endpoints[0])?.position;
    let p1 = sketch.point(line.endpoints[1])?.position;
    line_midpoint_and_normal(p0, p1)
}

pub(crate) fn line_midpoint_and_normal(
    p0: [f64; 2],
    p1: [f64; 2],
) -> Result<([f64; 2], [f64; 2]), SketchError> {
    let (dx, dy) = (p1[0] - p0[0], p1[1] - p0[1]);
    let len = dx.hypot(dy);
    if len <= crate::tolerances::DIRECTION_TOL {
        return Err(SketchError::Definition(
            "degenerate line for tangent".into(),
        ));
    }
    Ok((
        [(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5],
        [-dy / len, dx / len],
    ))
}

fn eval_arc(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let c = pt(recipe, 0);
    let r = recipe.primary_value.abs().max(1.0);
    let center = add_pt(sketch, c)?;
    let start = add_pt(sketch, [c[0] + r, c[1]])?;
    let end = add_pt(sketch, [c[0], c[1] + r])?;
    let aid = next_entity_id(sketch);
    sketch.add_arc(aid, center, [start, end], true)?;
    if recipe.construction {
        sketch.set_curve_construction(&[aid], true)?;
    }
    Ok(vec![center.0, start.0, end.0, aid.0])
}

fn eval_ellipse(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let center = add_pt(sketch, pt(recipe, 0))?;
    let major = recipe.primary_value.abs().max(1.0);
    let minor = recipe.secondary_value.abs().max(0.5).min(major);
    let eid = next_entity_id(sketch);
    let ellipse = SketchEllipse2D::new(eid, center, [1.0, 0.0], [major, minor])?;
    sketch.add_ellipse(ellipse)?;
    Ok(vec![center.0, eid.0])
}

fn eval_polygon(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let sides = recipe.count.clamp(3, 64) as usize;
    let (c, r) = (pt(recipe, 0), recipe.primary_value.abs().max(1.0));
    let mut pts = Vec::with_capacity(sides);
    for i in 0..sides {
        let theta = TAU * (i as f64) / (sides as f64);
        pts.push(add_pt(
            sketch,
            [c[0] + r * theta.cos(), c[1] + r * theta.sin()],
        )?);
    }
    let mut ids = Vec::with_capacity(sides);
    for i in 0..sides {
        ids.push(add_seg(sketch, pts[i], pts[(i + 1) % sides], recipe.construction)?.0);
    }
    Ok(ids)
}

/// Build straight or curved closed slots from real `SketchSlotPlacement::layout`.
fn eval_slot(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let width = recipe.secondary_value.abs().max(1.0);
    let placement = slot_placement_for(recipe)?;
    let layout = placement.layout(width)?;
    materialize_slot_layout(sketch, &layout, recipe.construction)
}

fn slot_placement_for(recipe: &SketchToolRecipe) -> Result<SketchSlotPlacement, SketchError> {
    let (a, b) = (pt(recipe, 0), pt(recipe, 1));
    Ok(match recipe.kind {
        SketchToolKind::StraightSlot => SketchSlotPlacement::Centers([a, b]),
        SketchToolKind::SlotOverall => SketchSlotPlacement::Overall([a, b]),
        SketchToolKind::SlotCenterPoint => SketchSlotPlacement::SlotCenter([a, b]),
        SketchToolKind::ArcSlot => SketchSlotPlacement::Arc {
            center: a,
            endpoints: [b, pt(recipe, 2)],
            counter_clockwise: true,
        },
        SketchToolKind::SlotCenterPointArc => SketchSlotPlacement::ArcCenterPoint {
            center: a,
            start: b,
            sweep: FRAC_PI_2,
        },
        _ => return Err(SketchError::Definition("not a slot tool".into())),
    })
}

fn materialize_slot_layout(
    sketch: &mut Sketch2D,
    layout: &SketchSlotLayout,
    construction: bool,
) -> Result<Vec<u64>, SketchError> {
    let mut pts = Vec::with_capacity(layout.points.len());
    for &p in &layout.points {
        pts.push(add_pt(sketch, p)?);
    }
    let mut ids = Vec::with_capacity(layout.members.len());
    for member in layout.members {
        ids.push(materialize_path_member(sketch, member, &pts, construction)?.0);
    }
    Ok(ids)
}

fn materialize_path_member(
    sketch: &mut Sketch2D,
    member: SketchPathMember,
    pts: &[SketchEntityId],
    construction: bool,
) -> Result<SketchEntityId, SketchError> {
    match member {
        SketchPathMember::Line([a, b]) => add_seg(sketch, pts[a], pts[b], construction),
        SketchPathMember::Arc {
            center,
            endpoints: [a, b],
            counter_clockwise: ccw,
        } => add_arc_seg(sketch, pts[center], [pts[a], pts[b]], ccw, construction),
    }
}

fn add_arc_seg(
    sketch: &mut Sketch2D,
    center: SketchEntityId,
    endpoints: [SketchEntityId; 2],
    ccw: bool,
    construction: bool,
) -> Result<SketchEntityId, SketchError> {
    let id = next_entity_id(sketch);
    sketch.add_arc(id, center, endpoints, ccw)?;
    if construction {
        sketch.set_curve_construction(&[id], true)?;
    }
    Ok(id)
}

fn eval_spline(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let fallback = [[0.0, 0.0], [5.0, 2.0], [10.0, 0.0]];
    let raw = if recipe.points.len() >= 2 {
        &recipe.points[..]
    } else {
        &fallback[..]
    };
    let mut ids = Vec::with_capacity(raw.len());
    for &p in raw {
        ids.push(add_pt(sketch, p)?);
    }
    let kind = spline_kind_for(recipe.kind);
    let sid = next_entity_id(sketch);
    sketch.add_spline(SketchSpline2D::new(sid, ids, false, kind)?)?;
    Ok(vec![sid.0])
}

fn spline_kind_for(kind: SketchToolKind) -> SketchSplineKind {
    if kind == SketchToolKind::SplineControlVertex {
        SketchSplineKind::Control
    } else {
        SketchSplineKind::Fit {
            method: SPLINE_FIT_SMOOTH,
        }
    }
}

fn eval_text(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let anchor = add_pt(sketch, pt(recipe, 0))?;
    let tid = next_entity_id(sketch);
    let style = text_style_from_recipe(recipe);
    sketch.add_text(SketchText2D {
        id: tid,
        anchor,
        style,
        parameter_bindings: Vec::new(),
        geometry_path: None,
    })?;
    Ok(vec![anchor.0, tid.0])
}

fn text_style_from_recipe(recipe: &SketchToolRecipe) -> SketchTextStyle {
    let content = if recipe.text.trim().is_empty() {
        "Text".into()
    } else {
        recipe.text.clone()
    };
    let size = recipe.primary_value.abs().max(0.1);
    SketchTextStyle {
        content,
        height: size,
        font_size: size,
        ..Default::default()
    }
}

fn eval_toggle_construction(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<Vec<u64>, SketchError> {
    let targets = tool_eval_ops::require_targets(recipe, 1)
        .map_err(|e| SketchError::Definition(e.to_string()))?;
    sketch.set_curve_construction(&targets, recipe.construction)?;
    Ok(targets.into_iter().map(|id| id.0).collect())
}
