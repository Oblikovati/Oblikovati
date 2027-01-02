// SPDX-License-Identifier: GPL-2.0-only
//! The fields of Rectangular Pattern as the settings of a grid (#4430).

use super::{
    SketchToolKind,
    pattern_picks::suppressed_text,
    pattern_shape::{
        MAXIMUM_COUNT, as_switch, boundary_of, count_of, rounded, suppressed, write_boundary,
    },
    pattern_stage::{DIRECTIONS, DirectionFields, FITTED, SUPPRESSED, has_direction, has_option},
    tool_recipe::SketchToolRecipe,
};
use crate::sketch::{SketchPatternDirection, SketchRectangularPatternDefinition};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

/// The panel shows a count of one as this count, because one copy is no pattern
/// (pattern-rectangular-10).
const SHOWN_FOR_ONE: f64 = 2.0;
const MM_PER_CM: f64 = 10.0;

/// The field with a value that no rectangular pattern can have.
pub(super) fn refused_grid(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Option<&'static str> {
    let mut copies = 1.0;
    for direction in used_directions(recipe) {
        let Ok(count) = count_of(recipe, direction.count, sheet) else {
            return Some(direction.count);
        };
        let spacing = recipe.value(direction.spacing, sheet);
        if !spacing.is_ok_and(|spacing| spacing > 0.0) {
            return Some(direction.spacing);
        }
        copies *= count.ceil();
        if copies > MAXIMUM_COUNT {
            return Some(direction.count);
        }
    }
    None
}

fn used_directions(recipe: &SketchToolRecipe) -> impl Iterator<Item = &'static DirectionFields> {
    let directions = DIRECTIONS.iter();
    directions.filter(|direction| has_direction(recipe, direction))
}

/// The settings of the recipe. The spacing can be negative here: the preview shows it, and
/// [`refused_grid`] stops the command.
pub(super) fn rectangular_of(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Result<SketchRectangularPatternDefinition, DomainError> {
    let seeds = recipe.resolve_entities(sheet)?.into_iter();
    let first = direction_of(recipe, &DIRECTIONS[0], sheet)?;
    let second = &DIRECTIONS[1];
    let second = has_direction(recipe, second).then(|| direction_of(recipe, second, sheet));
    let mut directions = vec![first];
    directions.extend(second.transpose()?);
    Ok(SketchRectangularPatternDefinition {
        seed: seeds.map(|seed| seed.id).collect(),
        directions,
        fitted: has_option(recipe, FITTED),
        suppressed: suppressed(recipe)?,
        boundary: boundary_of(recipe, sheet)?,
    })
}

fn direction_of(
    recipe: &SketchToolRecipe,
    fields: &DirectionFields,
    sheet: &ParameterSheet,
) -> Result<SketchPatternDirection, DomainError> {
    Ok(SketchPatternDirection {
        vector: vector_of(recipe, fields)?,
        count: count_of(recipe, fields.count, sheet)?,
        spacing: recipe.value(fields.spacing, sheet)?,
        reverse: has_option(recipe, fields.reverse.0),
        symmetric: has_option(recipe, fields.symmetric.0),
        parameter: None,
    })
}

/// The command line has no pick for a direction, thus the X axis of the sketch is the default.
fn vector_of(recipe: &SketchToolRecipe, fields: &DirectionFields) -> Result<[f64; 2], DomainError> {
    let raw = recipe.text(fields.vector);
    if raw.is_empty() {
        return Ok([1.0, 0.0]);
    }
    let parts = raw.split_once(',');
    let vector = parts.and_then(|(x, y)| Some([x.parse().ok()?, y.parse().ok()?]));
    vector.ok_or_else(|| recipe.refused(&format!("a direction \"x,y\", got {raw:?}")))
}

/// The recipe for an edit of the pattern; the reverse of [`rectangular_of`].
pub(super) fn rectangular_recipe(pattern: &SketchRectangularPatternDefinition) -> SketchToolRecipe {
    let mut recipe = SketchToolRecipe::new(SketchToolKind::RectangularPattern);
    recipe.entities = pattern.seed.iter().map(|seed| seed.0.to_string()).collect();
    let fields = [
        (SUPPRESSED, suppressed_text(&pattern.suppressed)),
        (FITTED, as_switch(pattern.fitted)),
    ];
    let fields = fields.map(|(id, text)| (id.to_owned(), text));
    recipe.fields.extend(fields);
    for (fields, direction) in DIRECTIONS.iter().zip(&pattern.directions) {
        write_direction(&mut recipe, fields, direction);
    }
    write_boundary(&mut recipe, pattern.boundary.as_ref());
    recipe
}

fn write_direction(
    recipe: &mut SketchToolRecipe,
    fields: &DirectionFields,
    direction: &SketchPatternDirection,
) {
    let [x, y] = direction.vector;
    let count = Some(direction.count).filter(|count| *count > 1.0);
    let count = count.unwrap_or(SHOWN_FOR_ONE);
    let spacing = rounded(direction.spacing * MM_PER_CM);
    let texts = [
        (fields.vector, format!("{x},{y}")),
        (fields.count, format!("{count} ul")),
        (fields.spacing, format!("{spacing} mm")),
        (fields.reverse.0, as_switch(direction.reverse)),
        (fields.symmetric.0, as_switch(direction.symmetric)),
    ];
    let texts = texts.map(|(id, text)| (id.to_owned(), text));
    recipe.fields.extend(texts);
}

#[cfg(test)]
#[path = "pattern_rectangular_tests.rs"]
mod tests;
