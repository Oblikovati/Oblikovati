// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation of a [`SketchToolRecipe`] in one sketch.

use super::{
    SketchToolKind,
    auto_dimension_tool::add_automatic,
    curve_picks::keep_on_curves,
    equation_shape::place_equation,
    line_inference::LineInference,
    offset_shape::place_offset,
    pattern_shape::place_pattern,
    pattern_stage::is_pattern,
    tool_modify::SketchModification,
    tool_place::placement,
    tool_recipe::{SketchToolRecipe, TANGENT_ARC, ToolPoint},
    tool_request::uses_contract,
    tool_sizes::{modification_dimensions, typed_sizes},
};
use crate::sketch::{Sketch2D, SketchEntityId, SketchError, SketchPlacementRecipe};
use oblikovati_api::wire::AddDimensionArgs;
use oblikovati_foundation::{DomainError, FeatureId, RecipeIdAllocator};
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};

/// Mutable context passed into sketch vertical-slice `FeatureSlice::evaluate`.
pub struct SketchEvalContext<'a> {
    pub sketch: &'a mut Sketch2D,
    pub parameters: &'a ParameterSheet,
    /// The identities of the document; an entity never gets an identity that was used before.
    pub ids: &'a mut RecipeIdAllocator,
    /// The relations that lines drawn with the mouse get; `None` gives no relations.
    pub(crate) inference: Option<LineInference>,
    /// The arc that the next fillet of the same radius becomes equal to.
    pub(crate) fillet_anchor: Option<super::fillet_memory::FilletAnchor>,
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

pub(crate) fn evaluate_tool_recipe(
    feature_id: FeatureId,
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<SketchEvalOutput, DomainError> {
    let edit = edit_sketch(recipe, ctx)?;
    let entities = edit.entities.into_iter().map(|id| id.0).collect();
    solve_sketch_output(feature_id, ctx, (entities, Vec::new()))
}

/// What a tool did in the sketch.
pub(crate) struct ToolEdit {
    /// The entities that the tool made or changed.
    pub entities: Vec<SketchEntityId>,
    /// The sizes that the user typed, as dimensions of these entities.
    pub sizes: Vec<AddDimensionArgs>,
}

/// Apply the tool to the sketch, without a solve.
/// The sketch stays unchanged when the tool refuses an input.
pub(crate) fn edit_sketch(
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<ToolEdit, DomainError> {
    if uses_contract(recipe.kind) {
        return Err(recipe.refused("a document that sends the contract request of this tool"));
    }
    if let Some(arc) = continued_arc(recipe) {
        return edit_sketch(&arc, ctx);
    }
    match recipe.kind {
        SketchToolKind::AutoDimension => add_automatic(recipe, ctx),
        SketchToolKind::EquationCurve => place_equation(recipe, ctx),
        SketchToolKind::Offset => place_offset(recipe, ctx),
        kind if is_pattern(kind) => place_pattern(recipe, ctx),
        _ => edit_with_points(recipe, ctx),
    }
}

fn edit_with_points(
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<ToolEdit, DomainError> {
    let points = recipe.resolve_points(ctx.sketch, ctx.parameters)?;
    if draws_shape(recipe) {
        return draw_shape(recipe, points, ctx);
    }
    apply_modification(recipe, points, ctx)
}

fn apply_modification(
    recipe: &SketchToolRecipe,
    points: Vec<ToolPoint>,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<ToolEdit, DomainError> {
    let entities = SketchModification {
        recipe,
        points,
        entities: recipe.resolve_entities(ctx.parameters)?,
        sheet: ctx.parameters,
        fillet_anchor: ctx.fillet_anchor,
        sketch: ctx.sketch,
        ids: ctx.ids,
    }
    .apply()?;
    Ok(ToolEdit {
        sizes: modification_dimensions(recipe, ctx.sketch, &entities),
        entities,
    })
}

/// A tangent arc that continues a segment of the sketch, as the tool that draws one arc.
pub(super) fn continued_arc(recipe: &SketchToolRecipe) -> Option<SketchToolRecipe> {
    let [start, end] = recipe.points.as_slice() else {
        return None;
    };
    let end = end.strip_prefix(TANGENT_ARC)?;
    Some(SketchToolRecipe {
        points: vec![start.clone(), end.to_owned()],
        construction: recipe.construction,
        chain: recipe.chain.clone(),
        ..SketchToolRecipe::new(SketchToolKind::TangentArc)
    })
}

/// Draw the shape. With inference, lines are aligned, and a point picked on a curve stays there.
fn draw_shape(
    recipe: &SketchToolRecipe,
    points: Vec<ToolPoint>,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<ToolEdit, DomainError> {
    let inference = ctx.inference.take();
    if let Some(inference) = inference.as_ref().filter(|_| draws_lines(recipe)) {
        return draw_lines(recipe, points, inference, ctx);
    }
    let joined = joined_points(recipe, &points, ctx.sketch);
    let shape = placement(recipe, joined, ctx.parameters)?;
    place(recipe, &shape, (&points, inference.as_ref()), ctx)
}

/// The points without the sketch points that the shape cannot use as its own. The tool Point makes
/// a second point at a point that is already in the drawing (point-10), and only shows a hidden
/// one.
fn joined_points(
    recipe: &SketchToolRecipe,
    points: &[ToolPoint],
    sketch: &Sketch2D,
) -> Vec<ToolPoint> {
    let mut points = points.to_vec();
    if recipe.kind == SketchToolKind::Point {
        let is_hidden = |id: &SketchEntityId| sketch.is_defining_point(*id);
        for point in &mut points {
            point.owned = point.owned.filter(is_hidden);
        }
    }
    points
}

fn place(
    recipe: &SketchToolRecipe,
    shape: &SketchPlacementRecipe,
    (picked, inference): (&[ToolPoint], Option<&LineInference>),
    ctx: &mut SketchEvalContext<'_>,
) -> Result<ToolEdit, DomainError> {
    let err = SketchError::into_domain_error;
    let placed = shape.commit(ctx.sketch, ctx.ids).map_err(err)?;
    if inference.is_some_and(LineInference::keeps_picked_curves) {
        let s = (shape, &placed);
        keep_on_curves(s, picked, ctx.sketch, ctx.parameters, ctx.ids).map_err(err)?;
    }
    if recipe.center_point {
        mark_center_points(ctx.sketch, &placed.members)?;
    }
    Ok(ToolEdit {
        sizes: typed_sizes(recipe, shape, &placed),
        entities: placed.members,
    })
}

fn mark_center_points(
    sketch: &mut Sketch2D,
    members: &[SketchEntityId],
) -> Result<(), DomainError> {
    let mut members = members.iter();
    let marked = members.try_for_each(|point| sketch.set_center_point(*point, true));
    marked.map_err(SketchError::into_domain_error)
}

/// Only a tool that draws separate lines infers relations; the other shapes have their own.
pub(super) fn draws_lines(recipe: &SketchToolRecipe) -> bool {
    use SketchToolKind as K;
    matches!(recipe.kind, K::Line | K::Centerline) && draws_shape(recipe)
}

fn draw_lines(
    recipe: &SketchToolRecipe,
    points: Vec<ToolPoint>,
    inference: &LineInference,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<ToolEdit, DomainError> {
    let refused = SketchError::into_domain_error;
    let units = ctx.parameters.units();
    let aligned = inference
        .align(ctx.sketch, points, units)
        .map_err(refused)?;
    let shape = placement(recipe, aligned.points.clone(), ctx.parameters)?;
    let picked = (aligned.points.as_slice(), Some(inference));
    let made = place(recipe, &shape, picked, ctx)?;
    // One entity for each segment, thus the number of a segment is the place of its entity.
    aligned
        .relate(ctx.sketch, &made.entities, ctx.parameters, ctx.ids)
        .map_err(refused)?;
    Ok(made)
}

const NON_DRAW_TOOLS: &[SketchToolKind] = &[
    SketchToolKind::Trim,
    SketchToolKind::Extend,
    SketchToolKind::Split,
    SketchToolKind::SplineInsertPoint,
    SketchToolKind::Fillet,
    SketchToolKind::Chamfer,
    SketchToolKind::Offset,
    SketchToolKind::Stretch,
    SketchToolKind::Scale,
    SketchToolKind::Rotate,
    SketchToolKind::Spline,
    SketchToolKind::SplineControlVertex,
    SketchToolKind::TangentArc,
    SketchToolKind::TangentCircle,
    SketchToolKind::Construction,
    SketchToolKind::Format,
    SketchToolKind::CloseLoop,
    SketchToolKind::Doctor,
    SketchToolKind::CreateBlock,
    SketchToolKind::CircularPattern,
    SketchToolKind::RectangularPattern,
    SketchToolKind::AutoDimension,
];

pub(super) fn draws_shape(recipe: &SketchToolRecipe) -> bool {
    if recipe.kind == SketchToolKind::Centerline {
        return recipe.entities.is_empty();
    }
    !NON_DRAW_TOOLS.contains(&recipe.kind)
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
