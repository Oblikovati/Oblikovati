// SPDX-License-Identifier: GPL-2.0-only
//! What the tool Offset makes from its source and its position (#4430).

use super::{
    offset_stage::{CONSTRAIN, DISTANCE, LOOP_SELECT, takes_position, takes_source},
    tool_eval::{SketchEvalContext, ToolEdit},
    tool_recipe::SketchToolRecipe,
    tool_sizes::dimension,
    transform_stage::is_on,
};
use crate::{
    sketch::{Sketch2D, SketchEntityId, SketchError, entity_id, offset_chain::OffsetChain},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_api::{
    types::{DIM_CONSTRAINT_OFFSET, DIM_CONSTRAINT_RADIUS, DimensionConstraintKind},
    wire::AddDimensionArgs,
};
use oblikovati_command_core::SketchPickCheck;
use oblikovati_foundation::{Dimension, DomainError, Quantity};
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeSet;

/// The source, and the distance of the result, positive on the left side of the source.
struct OffsetInput {
    sources: Vec<SketchEntityId>,
    chain: OffsetChain,
    distance: f64,
    is_typed: bool,
}

impl OffsetInput {
    fn read(
        recipe: &SketchToolRecipe,
        sketch: &Sketch2D,
        sheet: &ParameterSheet,
    ) -> Result<Self, DomainError> {
        let sources = sources(recipe, sketch, sheet)?;
        let chain = OffsetChain::of(sketch, &sources).map_err(SketchError::into_domain_error)?;
        let points = recipe.resolve_points(sketch, sheet)?;
        let pointed = points.first().map(|it| chain.distance_to(it.at));
        let typed = recipe.optional(DISTANCE, sheet)?;
        let distance = typed.map(|size| size * side_of(&chain, pointed));
        let no_place = || recipe.refused("an offset position or a distance, got none");
        Ok(Self {
            distance: distance.or(pointed).ok_or_else(no_place)?,
            is_typed: typed.is_some(),
            sources,
            chain,
        })
    }

    fn is_on_source(&self) -> bool {
        !self.is_typed && self.distance.abs() <= GEOMETRIC_COINCIDENCE_TOL
    }
}

/// The side of a typed distance. The pointer on the source shows no side, and the user can then
/// only want the inside.
fn side_of(chain: &OffsetChain, pointed: Option<f64>) -> f64 {
    let side = pointed.filter(|it| it.abs() > GEOMETRIC_COINCIDENCE_TOL);
    side.map_or_else(|| chain.inward(), f64::signum)
}

/// The picked curves; with Loop Select, also all curves that continue them.
fn sources(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> Result<Vec<SketchEntityId>, DomainError> {
    let picked = recipe.resolve_entities(sheet)?.into_iter();
    let curves = picked.flat_map(|picked| match is_on(recipe, LOOP_SELECT) {
        true => sketch.connected_curves(picked.id),
        false => vec![picked.id],
    });
    let mut seen = BTreeSet::new();
    let sources: Vec<_> = curves.filter(|curve| seen.insert(*curve)).collect();
    match sources.is_empty() {
        true => Err(recipe.refused("a source curve, got none")),
        false => Ok(sources),
    }
}

/// Make the curves; with Constrain Offset, also the relations and one dimension for the distance.
pub(super) fn place_offset(
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<ToolEdit, DomainError> {
    let input = OffsetInput::read(recipe, ctx.sketch, ctx.parameters)?;
    check_distance(recipe, &input)?;
    let associated = is_on(recipe, CONSTRAIN);
    let ids = &mut *ctx.ids;
    let mut next = || entity_id(ids).map_err(|cause| SketchError::Definition(cause.to_string()));
    let entities = input
        .chain
        .place(ctx.sketch, (input.distance, associated), &mut next)
        .map_err(SketchError::into_domain_error)?;
    let size =
        associated.then(|| driving_size(recipe, (ctx.sketch, ctx.parameters), &input, &entities));
    Ok(ToolEdit {
        sizes: size.transpose()?.flatten().into_iter().collect(),
        entities,
    })
}

fn check_distance(recipe: &SketchToolRecipe, input: &OffsetInput) -> Result<(), DomainError> {
    let typed = recipe.text(DISTANCE);
    if input.distance.abs() <= GEOMETRIC_COINCIDENCE_TOL {
        return Err(recipe.refused(&format!("a distance larger than 0, got {typed:?}")));
    }
    Ok(())
}

/// The dimension of the distance: from the first line, or between two circles. An arc without a
/// line and without a circle has its radius.
fn driving_size(
    recipe: &SketchToolRecipe,
    (sketch, sheet): (&Sketch2D, &ParameterSheet),
    input: &OffsetInput,
    made: &[SketchEntityId],
) -> Result<Option<AddDimensionArgs>, DomainError> {
    let text = distance_text(recipe, sheet, input.distance.abs())?;
    let pairs = || input.sources.iter().copied().zip(made.iter().copied());
    if let Some((source, line)) = pairs().find(|(source, _)| sketch.line(*source).is_ok()) {
        let start = sketch.line(line).map_err(SketchError::into_domain_error)?;
        let measured = [start.endpoints[0], source];
        return Ok(Some(size(&DIM_CONSTRAINT_OFFSET, &measured, &text)));
    }
    if let Some((source, circle)) = pairs().find(|(source, _)| sketch.circle(*source).is_ok()) {
        return Ok(Some(size(&DIM_CONSTRAINT_OFFSET, &[source, circle], &text)));
    }
    arc_size(recipe, (sketch, sheet), made)
}

fn arc_size(
    recipe: &SketchToolRecipe,
    (sketch, sheet): (&Sketch2D, &ParameterSheet),
    made: &[SketchEntityId],
) -> Result<Option<AddDimensionArgs>, DomainError> {
    let Some(arc) = made.iter().find(|arc| sketch.arc(**arc).is_ok()) else {
        return Ok(None);
    };
    let radius = sketch.arc_radius(*arc);
    let radius = radius.map_err(SketchError::into_domain_error)?;
    let text = length_text(recipe, sheet, radius)?;
    Ok(Some(size(&DIM_CONSTRAINT_RADIUS, &[*arc], &text)))
}

fn size(kind: &DimensionConstraintKind, of: &[SketchEntityId], text: &str) -> AddDimensionArgs {
    dimension(kind, of, "", text)
}

fn distance_text(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
    distance: f64,
) -> Result<String, DomainError> {
    match recipe.text(DISTANCE) {
        "" => length_text(recipe, sheet, distance),
        typed => Ok(typed.to_owned()),
    }
}

fn length_text(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
    length: f64,
) -> Result<String, DomainError> {
    let length = Quantity::new(length, Dimension::Length);
    let text = sheet.units().measured_expression(length);
    text.map_err(|cause| recipe.refused(&format!("a length with a unit: {cause}")))
}

/// Without a typed distance and with the pointer on the source, the result is on the source.
pub(super) fn previewed_source(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> Option<Vec<SketchEntityId>> {
    if !takes_position(recipe) {
        return None;
    }
    let input = OffsetInput::read(recipe, sketch, sheet).ok()?;
    input.is_on_source().then_some(input.sources)
}

/// The distance at the pointer, in centimeters; `None` while the tool needs a source.
pub(super) fn pointed_distance(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> Result<Option<f64>, DomainError> {
    if !takes_position(recipe) || recipe.points.is_empty() {
        return Ok(None);
    }
    let mut pointed = recipe.clone();
    pointed.fields.remove(DISTANCE);
    let input = OffsetInput::read(&pointed, sketch, sheet)?;
    Ok(Some(input.distance.abs()))
}

/// Look at a pick of Offset before the tool takes it; `None` for each other tool.
pub(super) fn check_offset(
    before: &SketchToolRecipe,
    after: &SketchToolRecipe,
    (sketch, sheet): (&Sketch2D, &ParameterSheet),
) -> Option<SketchPickCheck> {
    if takes_source(before) {
        return Some(check_source(before, after, sketch, sheet));
    }
    takes_position(before).then(|| check_position(after, sketch, sheet))
}

fn refused(field: Option<&'static str>, reason: Option<String>) -> SketchPickCheck {
    SketchPickCheck::Refused { field, reason }
}

/// A curve that has no offset, or that does not continue the other ones, is not a source.
fn check_source(
    before: &SketchToolRecipe,
    after: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> SketchPickCheck {
    if after.entities.len() == before.entities.len() {
        return SketchPickCheck::Fits;
    }
    let sources = sources(after, sketch, sheet);
    let chain = sources.and_then(|sources| {
        OffsetChain::of(sketch, &sources).map_err(SketchError::into_domain_error)
    });
    match chain {
        Ok(_) => SketchPickCheck::Fits,
        Err(cause) => refused(None, Some(cause.to_string())),
    }
}

fn check_position(
    after: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> SketchPickCheck {
    let typed = (!after.text(DISTANCE).is_empty()).then_some(DISTANCE);
    let input = match OffsetInput::read(after, sketch, sheet) {
        Ok(input) => input,
        Err(cause) => return refused(typed, Some(cause.to_string())),
    };
    if input.is_on_source() {
        let reason = "Select an offset position that is not on the source curve";
        return refused(None, Some(reason.into()));
    }
    let size = after.optional(DISTANCE, sheet);
    let is_positive = size.is_ok_and(|it| it.is_none_or(|it| it > 0.0));
    check_shapes(&input, typed, is_positive)
}

fn check_shapes(
    input: &OffsetInput,
    typed: Option<&'static str>,
    is_positive: bool,
) -> SketchPickCheck {
    match input.chain.shapes_at(input.distance) {
        Ok(_) if is_positive => SketchPickCheck::Fits,
        // The red value tells the reason, and the prompt stays.
        _ if typed.is_some() => refused(typed, None),
        Ok(_) => refused(None, None),
        Err(cause) => refused(None, Some(cause.to_string())),
    }
}

#[cfg(test)]
#[path = "offset_shape_tests.rs"]
mod tests;
