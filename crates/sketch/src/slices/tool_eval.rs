// SPDX-License-Identifier: GPL-2.0-only
//! Typed `SketchToolRecipe` and deterministic `Sketch2D` evaluation for all 27 sketch tools.

use super::SketchToolKind;
use crate::{
    error::SketchError,
    sketch2d::{Sketch2D, SketchSolveReport},
};
use oblikovati_foundation::{DomainError, FeatureId};
use oblikovati_parameters::ParameterSheet;
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

/// Mutable context passed into sketch vertical-slice `FeatureSlice::evaluate`.
pub struct SketchEvalContext<'a> {
    pub sketch: &'a mut Sketch2D,
    pub parameters: Option<&'a ParameterSheet>,
}

/// Output produced by evaluating one sketch tool or constraint vertical slice.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchEvalOutput {
    pub feature_id: FeatureId,
    pub created_entity_ids: Vec<u64>,
    pub created_constraint_ids: Vec<u64>,
    pub solve_report: SketchSolveReport,
}

/// Typed serializable recipe for executing any [`SketchToolKind`] vertical slice.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SketchToolRecipe {
    pub kind: SketchToolKind,
    pub points: Vec<[f64; 2]>,
    pub primary_value: f64,
    pub secondary_value: f64,
    pub count: u32,
    pub text: String,
    pub construction: bool,
}

impl SketchToolRecipe {
    /// Construct a default valid recipe for `kind` suitable for deterministic evaluation.
    pub fn default_for(kind: SketchToolKind) -> Self {
        Self {
            kind,
            points: vec![[0.0, 0.0], [10.0, 0.0], [5.0, 5.0]],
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
    let solve_report = ctx
        .sketch
        .solve(ctx.parameters)
        .map_err(SketchError::into_domain_error)?;
    Ok(SketchEvalOutput {
        feature_id,
        created_entity_ids: created,
        created_constraint_ids: Vec::new(),
        solve_report,
    })
}

fn apply_tool(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    match recipe.kind {
        SketchToolKind::Line | SketchToolKind::ProjectGeometry => eval_line(recipe, sketch),
        SketchToolKind::MidpointLine => eval_midpoint_line(recipe, sketch),
        SketchToolKind::Rectangle
        | SketchToolKind::CenterRectangle
        | SketchToolKind::ThreePointRectangle
        | SketchToolKind::ThreePointCenterRectangle => eval_rectangle(recipe, sketch),
        SketchToolKind::Circle | SketchToolKind::ThreePointCircle => eval_circle(recipe, sketch),
        SketchToolKind::ThreePointArc | SketchToolKind::CenterPointArc | SketchToolKind::Fillet => {
            eval_arc(recipe, sketch)
        }
        SketchToolKind::Point => Ok(vec![sketch.add_point(pt(recipe, 0), recipe.construction)?]),
        _ => apply_extended_tool(recipe, sketch),
    }
}

fn apply_extended_tool(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<Vec<u64>, SketchError> {
    match recipe.kind {
        SketchToolKind::Ellipse => eval_ellipse(recipe, sketch),
        SketchToolKind::Chamfer | SketchToolKind::Split | SketchToolKind::Offset => {
            eval_modify_segment(recipe, sketch)
        }
        SketchToolKind::Polygon => eval_polygon(recipe, sketch),
        SketchToolKind::StraightSlot | SketchToolKind::ArcSlot => eval_slot(recipe, sketch),
        SketchToolKind::Spline => eval_spline(recipe, sketch),
        SketchToolKind::Text => eval_text(recipe, sketch),
        SketchToolKind::CreateBlock | SketchToolKind::PlaceBlock | SketchToolKind::ExplodeBlock => {
            eval_block(recipe, sketch)
        }
        _ => eval_pattern(recipe, sketch),
    }
}

fn eval_line(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let p0 = sketch.add_point(pt(recipe, 0), recipe.construction)?;
    let p1 = sketch.add_point(pt(recipe, 1), recipe.construction)?;
    let line = sketch.add_line(p0, p1, recipe.construction)?;
    Ok(vec![p0, p1, line])
}

fn eval_midpoint_line(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<Vec<u64>, SketchError> {
    let mid = pt(recipe, 0);
    let half = pt(recipe, 1);
    let dx = half[0] - mid[0];
    let dy = half[1] - mid[1];
    let p0 = sketch.add_point([mid[0] - dx, mid[1] - dy], recipe.construction)?;
    let p1 = sketch.add_point([mid[0] + dx, mid[1] + dy], recipe.construction)?;
    let line = sketch.add_line(p0, p1, recipe.construction)?;
    Ok(vec![p0, p1, line])
}

fn eval_rectangle(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<Vec<u64>, SketchError> {
    let a = pt(recipe, 0);
    let dx = recipe.primary_value.abs().max(1.0);
    let dy = recipe.secondary_value.abs().max(1.0);
    let centered = matches!(
        recipe.kind,
        SketchToolKind::CenterRectangle | SketchToolKind::ThreePointCenterRectangle
    );
    let origin = if centered { [a[0] - dx, a[1] - dy] } else { a };
    Ok(sketch
        .add_rectangle(origin, [a[0] + dx, a[1] + dy], recipe.construction)?
        .to_vec())
}

fn eval_circle(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let center = sketch.add_point(pt(recipe, 0), recipe.construction)?;
    let circle = sketch.add_circle(center, recipe.primary_value, recipe.construction)?;
    Ok(vec![center, circle])
}

fn eval_arc(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let c = pt(recipe, 0);
    let r = recipe.primary_value;
    let center = sketch.add_point(c, recipe.construction)?;
    let start = sketch.add_point([c[0] + r, c[1]], recipe.construction)?;
    let end = sketch.add_point([c[0], c[1] + r], recipe.construction)?;
    let arc = sketch.add_arc(center, start, end, r, recipe.construction)?;
    Ok(vec![center, start, end, arc])
}

fn eval_ellipse(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let center = sketch.add_point(pt(recipe, 0), recipe.construction)?;
    let ellipse = sketch.add_ellipse(
        center,
        recipe.primary_value,
        recipe.secondary_value,
        0.0,
        recipe.construction,
    )?;
    Ok(vec![center, ellipse])
}

fn eval_modify_segment(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
) -> Result<Vec<u64>, SketchError> {
    let a = pt(recipe, 0);
    let b = pt(recipe, 1);
    let shift = if recipe.kind == SketchToolKind::Offset {
        recipe.primary_value
    } else {
        0.0
    };
    let p0 = sketch.add_point([a[0], a[1] + shift], recipe.construction)?;
    let p1 = sketch.add_point([b[0], b[1] + shift], recipe.construction)?;
    let line = sketch.add_line(p0, p1, recipe.construction)?;
    Ok(vec![p0, p1, line])
}

fn eval_polygon(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let sides = recipe.count.max(3) as usize;
    let center = pt(recipe, 0);
    let r = recipe.primary_value;
    let mut pts = Vec::with_capacity(sides);
    for i in 0..sides {
        let angle = TAU * (i as f64) / (sides as f64);
        let pos = [center[0] + r * angle.cos(), center[1] + r * angle.sin()];
        pts.push(sketch.add_point(pos, recipe.construction)?);
    }
    let mut ids = Vec::with_capacity(sides);
    for i in 0..sides {
        ids.push(sketch.add_line(pts[i], pts[(i + 1) % sides], recipe.construction)?);
    }
    Ok(ids)
}

fn eval_slot(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let a = pt(recipe, 0);
    let b = pt(recipe, 1);
    let half_w = (recipe.secondary_value * 0.5).max(0.5);
    let p0 = sketch.add_point([a[0], a[1] - half_w], recipe.construction)?;
    let p1 = sketch.add_point([b[0], b[1] - half_w], recipe.construction)?;
    let p2 = sketch.add_point([b[0], b[1] + half_w], recipe.construction)?;
    let p3 = sketch.add_point([a[0], a[1] + half_w], recipe.construction)?;
    Ok(vec![
        sketch.add_line(p0, p1, recipe.construction)?,
        sketch.add_line(p2, p3, recipe.construction)?,
    ])
}

fn eval_spline(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let pts = if recipe.points.len() >= 2 {
        recipe.points.clone()
    } else {
        vec![[0.0, 0.0], [5.0, 2.0], [10.0, 0.0]]
    };
    Ok(vec![sketch.add_spline(pts, false, recipe.construction)?])
}

fn eval_text(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let content = if recipe.text.trim().is_empty() {
        "Text"
    } else {
        recipe.text.as_str()
    };
    Ok(vec![sketch.add_text(
        pt(recipe, 0),
        content,
        "Sans",
        recipe.primary_value,
    )?])
}

fn eval_block(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let name = if recipe.text.trim().is_empty() {
        "Block1"
    } else {
        recipe.text.as_str()
    };
    Ok(vec![sketch.add_block_instance(name, pt(recipe, 0), 0.0)?])
}

fn eval_pattern(recipe: &SketchToolRecipe, sketch: &mut Sketch2D) -> Result<Vec<u64>, SketchError> {
    let origin = pt(recipe, 0);
    let count = recipe.count.clamp(1, 20);
    let step = recipe.primary_value.abs().max(1.0);
    let mut ids = Vec::new();
    for i in 0..count {
        let pos = [origin[0] + (i as f64) * step, origin[1]];
        ids.push(sketch.add_point(pos, recipe.construction)?);
    }
    Ok(ids)
}

fn pt(recipe: &SketchToolRecipe, index: usize) -> [f64; 2] {
    recipe
        .points
        .get(index)
        .copied()
        .unwrap_or([(index as f64) * 5.0, 0.0])
}
