// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation of a [`SketchToolRecipe`] in one sketch.

use super::{
    SketchToolKind,
    line_inference::LineInference,
    tool_modify::SketchModification,
    tool_place::placement,
    tool_recipe::{SketchToolRecipe, ToolPoint},
    tool_request::uses_contract,
};
use crate::sketch::{Sketch2D, SketchEntityId, SketchError};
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
    let entities = edit_sketch(recipe, ctx)?;
    let entities = entities.into_iter().map(|id| id.0).collect();
    solve_sketch_output(feature_id, ctx, (entities, Vec::new()))
}

/// Apply the tool to the sketch, without a solve; returns the entities that it made or changed.
/// The sketch stays unchanged when the tool refuses an input.
pub(crate) fn edit_sketch(
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<Vec<SketchEntityId>, DomainError> {
    if uses_contract(recipe.kind) {
        return Err(recipe.refused("a document that sends the contract request of this tool"));
    }
    let points = recipe.resolve_points(ctx.sketch, ctx.parameters)?;
    if let Some(inference) = ctx.inference.take().filter(|_| draws_lines(recipe)) {
        return draw_lines(recipe, points, &inference, ctx);
    }
    if draws_shape(recipe) {
        return placement(recipe, points, ctx.parameters)?
            .commit(ctx.sketch, ctx.ids)
            .map_err(SketchError::into_domain_error);
    }
    SketchModification {
        recipe,
        points,
        entities: recipe.resolve_entities(ctx.parameters)?,
        sheet: ctx.parameters,
        sketch: ctx.sketch,
        ids: ctx.ids,
    }
    .apply()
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
) -> Result<Vec<SketchEntityId>, DomainError> {
    let refused = SketchError::into_domain_error;
    let units = ctx.parameters.units();
    let aligned = inference
        .align(ctx.sketch, points, units)
        .map_err(refused)?;
    let made = placement(recipe, aligned.points.clone(), ctx.parameters)?
        .commit(ctx.sketch, ctx.ids)
        .map_err(refused)?;
    let is_line = |id: &SketchEntityId| ctx.sketch.line(*id).is_ok();
    let lines: Vec<_> = made.iter().copied().filter(is_line).collect();
    aligned
        .relate(ctx.sketch, &lines, ctx.parameters, ctx.ids)
        .map_err(refused)?;
    Ok(made)
}

pub(super) fn draws_shape(recipe: &SketchToolRecipe) -> bool {
    use SketchToolKind as K;
    match recipe.kind {
        // Centerline draws a line, or changes the selected lines.
        K::Centerline => recipe.entities.is_empty(),
        K::Trim
        | K::Extend
        | K::Split
        | K::Fillet
        | K::Chamfer
        | K::Stretch
        | K::Scale
        | K::Spline
        | K::SplineControlVertex
        | K::TangentArc
        | K::TangentCircle
        | K::Construction => false,
        _ => true,
    }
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
