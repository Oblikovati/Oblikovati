// SPDX-License-Identifier: GPL-2.0-only
//! The fields of Circular Pattern as the settings of a pattern about an axis (#4430).

use super::{
    SketchToolKind,
    pattern_picks::suppressed_text,
    pattern_shape::{
        as_switch, boundary_of, count_of, place_text, rounded, suppressed, write_boundary,
    },
    pattern_stage::{ANGLE, COUNT, FITTED, REVERSE, SUPPRESSED, SYMMETRIC, has_option},
    tool_recipe::SketchToolRecipe,
};
use crate::sketch::{Sketch2D, SketchCircularPatternDefinition};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

fn sweep_of(recipe: &SketchToolRecipe, sheet: &ParameterSheet) -> Result<f64, DomainError> {
    let sweep = recipe.value(ANGLE, sheet)?;
    if sweep >= 0.0 {
        return Ok(sweep);
    }
    Err(recipe.refused(&format!("an angle of 0 rad or more, got {sweep} rad")))
}

/// The field with a value that no circular pattern can have.
pub(super) fn refused_turn(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Option<&'static str> {
    match (count_of(recipe, COUNT, sheet), sweep_of(recipe, sheet)) {
        (Err(_), _) => Some(COUNT),
        (_, Err(_)) => Some(ANGLE),
        _ => None,
    }
}

pub(super) fn circular_of(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> Result<SketchCircularPatternDefinition, DomainError> {
    let seeds = recipe.resolve_entities(sheet)?.into_iter();
    let count = count_of(recipe, COUNT, sheet)?;
    Ok(SketchCircularPatternDefinition {
        seed: seeds.map(|seed| seed.id).collect(),
        center: axis_of(recipe, sketch, sheet)?,
        count: count.floor() as u32,
        sweep_radians: sweep_of(recipe, sheet)?,
        suppressed: suppressed(recipe)?,
        count_value: Some(count),
        fitted: has_option(recipe, FITTED),
        reverse: has_option(recipe, REVERSE),
        symmetric: has_option(recipe, SYMMETRIC),
        boundary: boundary_of(recipe, sheet)?,
    })
}

fn axis_of(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> Result<[f64; 2], DomainError> {
    let axis = recipe.resolve_points(sketch, sheet)?.first().copied();
    let axis = axis.ok_or_else(|| recipe.refused("a point for the axis, got none"))?;
    Ok(axis.at)
}

/// The recipe for an edit of the pattern; the reverse of [`circular_of`].
pub(super) fn circular_recipe(pattern: &SketchCircularPatternDefinition) -> SketchToolRecipe {
    let mut recipe = SketchToolRecipe::new(SketchToolKind::CircularPattern);
    recipe.entities = pattern.seed.iter().map(|seed| seed.0.to_string()).collect();
    recipe.points = vec![place_text(pattern.center)];
    let degrees = rounded(pattern.sweep_radians.to_degrees());
    let fields = [
        (COUNT, format!("{} ul", pattern.display_count())),
        (ANGLE, format!("{degrees} deg")),
        (SUPPRESSED, suppressed_text(&pattern.suppressed)),
        (FITTED, as_switch(pattern.fitted)),
        (REVERSE, as_switch(pattern.reverse)),
        (SYMMETRIC, as_switch(pattern.symmetric)),
    ];
    let fields = fields.map(|(id, text)| (id.to_owned(), text));
    recipe.fields.extend(fields);
    write_boundary(&mut recipe, pattern.boundary.as_ref());
    recipe
}
