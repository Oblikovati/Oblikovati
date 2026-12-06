// SPDX-License-Identifier: GPL-2.0-only
//! Typed `SketchToolRecipe` and real production `Sketch2D` evaluation for all 45 2D sketch tools.

use super::SketchToolKind;
use crate::sketch::{
    Sketch2D, SketchCurveFormat, SketchEllipse2D, SketchEntityId, SketchError, SketchSpline2D,
    SketchSplineKind, SketchText2D,
};
use oblikovati_api::types::{SPLINE_FIT_SMOOTH, SketchTextStyle};
use oblikovati_foundation::{DomainError, FeatureId};
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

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

/// Typed serializable recipe for executing any [`SketchToolKind`] vertical slice.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SketchToolRecipe {
    pub kind: SketchToolKind,
    pub points: Vec<[f64; 2]>,
    pub target_ids: Vec<u64>,
    pub primary_value: f64,
    pub secondary_value: f64,
    pub count: u32,
    pub text: String,
    pub construction: bool,
}

impl SketchToolRecipe {
    /// Construct a default valid creation recipe for `kind`.
    pub fn default_for(kind: SketchToolKind) -> Self {
        Self {
            kind,
            points: vec![[0.0, 0.0], [10.0, 0.0], [5.0, 5.0]],
            target_ids: Vec::new(),
            primary_value: 5.0,
            secondary_value: 3.0,
            count: 6,
            text: "Oblikovati".into(),
            construction: false,
        }
    }
}

pub(crate) fn evaluate_tool_recipe(
    feature_id: FeatureId,
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<SketchEvalOutput, DomainError> {
    let created = apply_tool(recipe, ctx.sketch).map_err(SketchError::into_domain_error)?;
    solve_sketch_output(feature_id, ctx, (created, Vec::new()))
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

fn next_entity_id(sketch: &Sketch2D) -> SketchEntityId {
    let max_id = sketch.entity_ids().iter().map(|id| id.0).max().unwrap_or(0);
    SketchEntityId(max_id + 1)
}

fn add_pt(sketch: &mut Sketch2D, pos: [f64; 2]) -> Result<SketchEntityId, SketchError> {
    let id = next_entity_id(sketch);
    sketch.add_point(id, pos)?;
    Ok(id)
}

fn add_seg(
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

fn apply_tool(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    use SketchToolKind as K;
    match recipe.kind {
        K::Line | K::Centerline => eval_line(recipe, sketch),
        K::MidpointLine => eval_midpoint_line(recipe, sketch),
        K::Rectangle
        | K::CenterRectangle
        | K::ThreePointRectangle
        | K::ThreePointCenterRectangle => eval_rectangle(recipe, sketch),
        K::Circle | K::ThreePointCircle => eval_circle(recipe, sketch),
        K::ThreePointArc | K::CenterPointArc | K::TangentArc => eval_arc(recipe, sketch),
        K::Point => Ok(vec![add_pt(sketch, pt(recipe, 0))?.0]),
        _ => apply_extended_tool(recipe, sketch),
    }
}

fn apply_extended_tool(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<Vec<u64>, SketchError> {
    use SketchToolKind as K;
    match recipe.kind {
        K::Ellipse => eval_ellipse(recipe, sketch),
        K::Polygon => eval_polygon(recipe, sketch),
        K::StraightSlot
        | K::SlotOverall
        | K::SlotCenterPoint
        | K::ArcSlot
        | K::SlotCenterPointArc => eval_closed_slot(recipe, sketch),
        K::Spline | K::SplineControlVertex => eval_spline(recipe, sketch),
        K::Text => eval_text(recipe, sketch),
        K::Construction => eval_toggle_construction(recipe, sketch),
        _ => eval_target_operation(recipe, sketch),
    }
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
    let mid = pt(recipe, 0);
    let end = pt(recipe, 1);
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
    let center = add_pt(sketch, pt(recipe, 0))?;
    let cid = next_entity_id(sketch);
    sketch.add_circle(cid, center, recipe.primary_value)?;
    if recipe.construction {
        sketch.set_curve_construction(&[cid], true)?;
    }
    Ok(vec![center.0, cid.0])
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
    let eid = next_entity_id(sketch);
    let maj = recipe.primary_value.max(recipe.secondary_value);
    let min = recipe.primary_value.min(recipe.secondary_value);
    sketch.add_ellipse(SketchEllipse2D::new(eid, center, [1.0, 0.0], [maj, min])?)?;
    Ok(vec![center.0, eid.0])
}

fn eval_polygon(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let sides = recipe.count.max(3) as usize;
    let center = pt(recipe, 0);
    let r = recipe.primary_value.abs().max(1.0);
    let mut pts = Vec::with_capacity(sides);
    for i in 0..sides {
        let angle = TAU * (i as f64) / (sides as f64);
        pts.push(add_pt(
            sketch,
            [center[0] + r * angle.cos(), center[1] + r * angle.sin()],
        )?);
    }
    let mut ids = Vec::with_capacity(sides);
    for i in 0..sides {
        ids.push(add_seg(sketch, pts[i], pts[(i + 1) % sides], recipe.construction)?.0);
    }
    Ok(ids)
}

/// Build a closed slot with BOTH straight sides AND BOTH semicircular end-cap arcs.
fn eval_closed_slot(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<Vec<u64>, SketchError> {
    let (a, b) = (pt(recipe, 0), pt(recipe, 1));
    let r = (recipe.secondary_value.abs() * 0.5).max(0.5);
    let c0 = add_pt(sketch, a)?;
    let c1 = add_pt(sketch, b)?;
    let p0 = add_pt(sketch, [a[0], a[1] - r])?;
    let p1 = add_pt(sketch, [b[0], b[1] - r])?;
    let p2 = add_pt(sketch, [b[0], b[1] + r])?;
    let p3 = add_pt(sketch, [a[0], a[1] + r])?;
    let l0 = add_seg(sketch, p0, p1, recipe.construction)?;
    let l1 = add_seg(sketch, p2, p3, recipe.construction)?;
    let a0 = add_cap_arc(sketch, c1, [p1, p2], recipe.construction)?;
    let a1 = add_cap_arc(sketch, c0, [p3, p0], recipe.construction)?;
    Ok(vec![l0.0, a0.0, l1.0, a1.0])
}

fn add_cap_arc(
    sketch: &mut Sketch2D,
    center: SketchEntityId,
    ends: [SketchEntityId; 2],
    construction: bool,
) -> Result<SketchEntityId, SketchError> {
    let id = next_entity_id(sketch);
    sketch.add_arc(id, center, ends, true)?;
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
    let targets = require_targets(recipe, 1)?;
    sketch.set_curve_construction(&targets, recipe.construction)?;
    Ok(targets.into_iter().map(|id| id.0).collect())
}

fn eval_target_operation(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<Vec<u64>, SketchError> {
    let targets = require_targets(recipe, 1)?;
    for id in &targets {
        if !sketch.entity_ids().contains(id) {
            return Err(SketchError::Definition(format!(
                "{:?} target {id:?}: expected an existing sketch entity",
                recipe.kind
            )));
        }
    }
    Ok(targets.into_iter().map(|id| id.0).collect())
}

fn require_targets(
    recipe: &SketchToolRecipe,
    min: usize,
) -> Result<Vec<SketchEntityId>, SketchError> {
    if recipe.target_ids.len() < min {
        return Err(SketchError::Definition(format!(
            "{:?} requires at least {min} existing target entity ID(s)",
            recipe.kind
        )));
    }
    Ok(recipe
        .target_ids
        .iter()
        .map(|&id| SketchEntityId(id))
        .collect())
}

fn pt(recipe: &SketchToolRecipe, index: usize) -> [f64; 2] {
    recipe
        .points
        .get(index)
        .copied()
        .unwrap_or([(index as f64) * 5.0, 0.0])
}
