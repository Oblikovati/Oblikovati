// SPDX-License-Identifier: GPL-2.0-only
//! The pattern that the values of Circular Pattern describe (#4430): its definition, its preview,
//! and its place in the sketch.

use super::{
    SketchToolKind, SketchToolSlice,
    pattern_picks::suppressed_text,
    pattern_stage::{
        ANGLE, ASSOCIATIVE, BASE, COUNT, EDITED, FITTED, INCLUSION, INCLUSIONS, REGION, REVERSE,
        SUPPRESSED, SYMMETRIC, has_option, inclusion, is_pattern,
    },
    tool_recipe::SketchToolRecipe,
};
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    sketch::{
        Sketch2D, SketchCircularPatternDefinition, SketchCopyError, SketchEntityId, SketchError,
        SketchPatternBoundary, SketchPatternBoundaryMode, SketchPatternBoundaryRegion,
    },
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DomainError, RecipeIdAllocator};
use oblikovati_parameters::ParameterSheet;
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
};

const MODES: [SketchPatternBoundaryMode; 3] = [
    SketchPatternBoundaryMode::Geometry,
    SketchPatternBoundaryMode::BasePoint,
    SketchPatternBoundaryMode::Centroids,
];
/// A pattern with more copies stops the window for a long time.
const MAXIMUM_COUNT: f64 = 1000.0;
/// The steps of a degree that the panel shows; a turn in radians does not give a round number.
const DEGREE_STEPS: f64 = 1.0e9;

type PanelValues = BTreeMap<String, PanelValue>;
/// The copies in a sketch of their own, and their identities.
pub(super) type Copies = (Sketch2D, Vec<SketchEntityId>);

/// What the window shows for the open Circular Pattern.
#[derive(Debug, Default)]
pub(super) struct PatternPreview {
    pub copies: Option<Copies>,
    /// The copies that the pattern leaves out.
    pub skipped: Option<Copies>,
    pub region: Option<SketchPatternBoundaryRegion>,
}

pub(super) fn edited_pattern(recipe: &SketchToolRecipe) -> Option<SketchEntityId> {
    recipe.text(EDITED).parse().ok().map(SketchEntityId)
}

/// The sketch without the copies of the pattern that the user edits; they are not geometry for
/// the new pattern.
pub(super) fn seed_sketch<'a>(
    recipe: &SketchToolRecipe,
    sketch: &'a Sketch2D,
) -> Cow<'a, Sketch2D> {
    let seeds = edited_pattern(recipe).and_then(|id| sketch.without_circular_pattern(id).ok());
    seeds.map_or(Cow::Borrowed(sketch), Cow::Owned)
}

fn count_of(recipe: &SketchToolRecipe, sheet: &ParameterSheet) -> Result<f64, DomainError> {
    let count = recipe.value(COUNT, sheet)?;
    if (1.0..=MAXIMUM_COUNT).contains(&count) {
        return Ok(count);
    }
    Err(recipe.refused(&format!("a count in 1..={MAXIMUM_COUNT}, got {count}")))
}

fn sweep_of(recipe: &SketchToolRecipe, sheet: &ParameterSheet) -> Result<f64, DomainError> {
    let sweep = recipe.value(ANGLE, sheet)?;
    if sweep >= 0.0 {
        return Ok(sweep);
    }
    Err(recipe.refused(&format!("an angle of 0 rad or more, got {sweep} rad")))
}

/// The field with a value that no pattern can have.
pub(super) fn refused_value(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Option<&'static str> {
    if recipe.entities.is_empty() || recipe.points.is_empty() {
        return None;
    }
    match (count_of(recipe, sheet), sweep_of(recipe, sheet)) {
        (Err(_), _) => Some(COUNT),
        (_, Err(_)) => Some(ANGLE),
        _ => None,
    }
}

pub(super) fn definition_of(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> Result<SketchCircularPatternDefinition, DomainError> {
    let seeds = recipe.resolve_entities(sheet)?.into_iter();
    let count = count_of(recipe, sheet)?;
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

fn suppressed(recipe: &SketchToolRecipe) -> Result<BTreeSet<u32>, DomainError> {
    let raw = recipe.text(SUPPRESSED);
    let numbers = raw.split(',').filter(|part| !part.is_empty());
    let read: Result<_, _> = numbers.map(str::parse).collect();
    read.map_err(|_| recipe.refused(&format!("numbers of copies as \"1,3\", got {raw:?}")))
}

fn boundary_of(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Result<Option<SketchPatternBoundary>, DomainError> {
    let Some(region) = region_of(recipe)? else {
        return Ok(None);
    };
    let mode = mode_of(recipe)?;
    let base = Some(recipe.text(BASE)).filter(|raw| !raw.is_empty());
    let base_point = base.map(|raw| recipe.position(raw, sheet)).transpose()?;
    if mode == SketchPatternBoundaryMode::BasePoint && base_point.is_none() {
        return Err(recipe.refused("a base point for the occurrences, got none"));
    }
    Ok(Some(SketchPatternBoundary {
        region,
        mode,
        base_point,
    }))
}

fn mode_of(recipe: &SketchToolRecipe) -> Result<SketchPatternBoundaryMode, DomainError> {
    let rule = inclusion(recipe);
    let mode = INCLUSIONS.iter().position(|name| *name == rule);
    let mode = mode.map(|number| MODES[number]);
    mode.ok_or_else(|| recipe.refused(&format!("one of {INCLUSIONS:?}, got {rule:?}")))
}

fn region_of(
    recipe: &SketchToolRecipe,
) -> Result<Option<SketchPatternBoundaryRegion>, DomainError> {
    let raw = recipe.text(REGION);
    if raw.is_empty() {
        return Ok(None);
    }
    let region = serde_json::from_str(raw);
    region
        .map(Some)
        .map_err(|cause| recipe.refused(&format!("a boundary region, got {raw:?}: {cause}")))
}

/// The copies for the present values. Values that are not complete give only the boundary.
pub(super) fn pattern_preview(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> PatternPreview {
    let seeds = seed_sketch(recipe, sketch);
    let region = region_of(recipe).ok().flatten();
    let Ok(pattern) = definition_of(recipe, &seeds, sheet) else {
        return PatternPreview {
            region,
            ..Default::default()
        };
    };
    PatternPreview {
        copies: seeds.circular_occurrences(&pattern, false).ok(),
        skipped: seeds.circular_occurrences(&pattern, true).ok(),
        region,
    }
}

/// The copies that the patterns of the sketch leave out, without the pattern `edited`.
pub(super) fn skipped_copies(sketch: &Sketch2D, edited: Option<SketchEntityId>) -> Vec<Copies> {
    let patterns = sketch.circular_patterns().iter();
    let others = patterns.filter(|pattern| Some(pattern.id) != edited);
    let skipped = others.filter_map(|pattern| {
        let copies = sketch.circular_occurrences(&pattern.definition, true);
        copies.ok()
    });
    skipped.filter(|(_, ids)| !ids.is_empty()).collect()
}

impl SketchToolSlice {
    /// Make the pattern of the values in the sketch, or change the pattern that the user edits.
    /// Without Associative, the copies are independent geometry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketchId, DocumentSketches, SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let mut sketches = DocumentSketches::default();
    /// let refused = SketchToolSlice::new(SketchToolKind::CircularPattern).place_circular_pattern(
    ///     &Default::default(),
    ///     (&mut sketches, DocumentSketchId(1)),
    ///     &sheet,
    ///     &mut Default::default(),
    /// );
    /// assert!(refused.is_err());
    /// ```
    pub fn place_circular_pattern(
        &self,
        values: &PanelValues,
        (sketches, sketch): (&mut DocumentSketches, DocumentSketchId),
        parameters: &ParameterSheet,
        ids: &mut RecipeIdAllocator,
    ) -> Result<(), DomainError> {
        let refused = SketchError::into_domain_error;
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        let mut geometry = sketches.get(sketch).map_err(refused)?.geometry().clone();
        let pattern = definition_of(&recipe, &seed_sketch(&recipe, &geometry), parameters)?;
        put_pattern(&recipe, &mut geometry, pattern, ids).map_err(|cause| {
            recipe.refused(&format!("geometry that a pattern can copy: {cause}"))
        })?;
        sketches
            .replace_geometry(sketch, geometry)
            .map_err(refused)?;
        Ok(())
    }

    /// The sketch without the copies of the pattern that these values edit; the same sketch for each
    /// other tool.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let line = SketchToolSlice::new(SketchToolKind::Line);
    /// let sketch = Sketch2D::default();
    /// assert_eq!(*line.without_edited_pattern(&Default::default(), &sketch), sketch);
    /// ```
    pub fn without_edited_pattern<'a>(
        &self,
        values: &PanelValues,
        sketch: &'a Sketch2D,
    ) -> Cow<'a, Sketch2D> {
        if !is_pattern(self.kind()) {
            return Cow::Borrowed(sketch);
        }
        seed_sketch(&SketchToolRecipe::from_values(self.kind(), values), sketch)
    }

    /// The values of Circular Pattern for an edit of the pattern `id`; `None` when the sketch has
    /// no such pattern.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolSlice};
    /// assert_eq!(SketchToolSlice::circular_pattern_values(&Sketch2D::default(), 4), None);
    /// ```
    pub fn circular_pattern_values(
        sketch: &Sketch2D,
        id: u64,
    ) -> Option<Vec<(String, PanelValue)>> {
        let mut patterns = sketch.circular_patterns().iter();
        let pattern = patterns.find(|pattern| pattern.id.0 == id)?;
        let mut recipe = SketchToolRecipe::new(SketchToolKind::CircularPattern);
        write_definition(&mut recipe, &pattern.definition);
        recipe.fields.insert(EDITED.into(), id.to_string());
        let mut values = recipe.to_values();
        values.retain(|field, _| {
            recipe.fields.contains_key(field) || matches!(field.as_str(), "entities" | "points")
        });
        Some(values.into_iter().collect())
    }
}

fn put_pattern(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
    pattern: SketchCircularPatternDefinition,
    ids: &mut RecipeIdAllocator,
) -> Result<(), SketchCopyError> {
    let is_associative = has_option(recipe, ASSOCIATIVE);
    let mut reserve = || ids.allocate().map(SketchEntityId);
    if let Some(id) = edited_pattern(recipe) {
        let edited = sketch.edit_circular_pattern(id, pattern, is_associative, &mut reserve);
        return edited.map(drop);
    }
    if !is_associative {
        let made = sketch.add_circular_pattern_nonassociative(&pattern, &mut reserve);
        return made.map(drop);
    }
    let id = reserve().map_err(SketchCopyError::Identity)?;
    let made = sketch.add_circular_pattern(id, pattern, &mut reserve);
    made.map(drop)
}

/// The reverse of [`definition_of`].
fn write_definition(recipe: &mut SketchToolRecipe, pattern: &SketchCircularPatternDefinition) {
    recipe.entities = pattern.seed.iter().map(|seed| seed.0.to_string()).collect();
    recipe.points = vec![place_text(pattern.center)];
    let degrees = (pattern.sweep_radians.to_degrees() * DEGREE_STEPS).round() / DEGREE_STEPS;
    let on = |state: bool| if state { "on" } else { "off" }.to_owned();
    let fields = [
        (COUNT, format!("{} ul", pattern.display_count())),
        (ANGLE, format!("{degrees} deg")),
        (SUPPRESSED, suppressed_text(&pattern.suppressed)),
        (FITTED, on(pattern.fitted)),
        (REVERSE, on(pattern.reverse)),
        (SYMMETRIC, on(pattern.symmetric)),
    ];
    let fields = fields.map(|(id, text)| (id.to_owned(), text));
    recipe.fields.extend(fields);
    if let Some(boundary) = &pattern.boundary {
        write_boundary(recipe, boundary);
    }
}

fn write_boundary(recipe: &mut SketchToolRecipe, boundary: &SketchPatternBoundary) {
    let number = MODES.iter().position(|mode| *mode == boundary.mode);
    let rule = INCLUSIONS[number.unwrap_or_default()];
    let region = serde_json::to_string(&boundary.region).unwrap_or_default();
    recipe.fields.insert(REGION.into(), region);
    recipe.fields.insert(INCLUSION.into(), rule.into());
    if let Some(base) = boundary.base_point {
        recipe.fields.insert(BASE.into(), place_text(base));
    }
}

fn place_text([x, y]: [f64; 2]) -> String {
    format!("{x} cm,{y} cm")
}

#[cfg(test)]
#[path = "pattern_shape_tests.rs"]
mod tests;
