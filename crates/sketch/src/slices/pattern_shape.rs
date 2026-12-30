// SPDX-License-Identifier: GPL-2.0-only
//! The pattern that the values of a pattern tool describe (#4430): its definition, its preview,
//! and its place in the sketch.

use super::{
    SketchToolKind, SketchToolSlice,
    pattern_circular::{circular_of, circular_recipe, refused_turn},
    pattern_picks::{PatternIndex, toggled_copies},
    pattern_rectangular::{rectangular_of, rectangular_recipe, refused_grid},
    pattern_stage::{
        ASSOCIATIVE, BASE, EDITED, INCLUSION, INCLUSIONS, REGION, SUPPRESSED, has_option,
        inclusion, is_grid, is_pattern, is_placed,
    },
    tool_eval::{SketchEvalContext, ToolEdit},
    tool_recipe::SketchToolRecipe,
};
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    sketch::{
        PatternDefinition, Sketch2D, SketchCircularPatternDefinition, SketchCopyError,
        SketchEntityId, SketchError, SketchPatternBoundary, SketchPatternBoundaryMode,
        SketchPatternBoundaryRegion, SketchRectangularPatternDefinition,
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
pub(super) const MAXIMUM_COUNT: f64 = 1000.0;
/// The steps of a unit that the panel shows; a change of the unit does not give a round number.
const SHOWN_STEPS: f64 = 1.0e9;

type PanelValues = BTreeMap<String, PanelValue>;
/// The copies in a sketch of their own, and their identities.
pub(super) type Copies = (Sketch2D, Vec<SketchEntityId>);

/// The settings of a pattern of one of the two kinds.
pub(super) enum PatternShape {
    Circular(SketchCircularPatternDefinition),
    Rectangular(SketchRectangularPatternDefinition),
}

impl PatternShape {
    fn copies(&self, sketch: &Sketch2D, skipped: bool) -> Option<Copies> {
        match self {
            Self::Circular(pattern) => sketch.pattern_copies(pattern, skipped).ok(),
            Self::Rectangular(pattern) => {
                let shown = pattern.as_preview();
                sketch.pattern_copies(&shown, skipped).ok()
            }
        }
    }

    /// The suppressed copies after a click, as a text; `None` when no copy is there.
    pub(super) fn toggled(&self, sketch: &Sketch2D, click: ([f64; 2], f64)) -> Option<String> {
        match self {
            Self::Circular(pattern) => toggled_copies(pattern, sketch, click),
            Self::Rectangular(pattern) => toggled_copies(&pattern.as_preview(), sketch, click),
        }
    }

    /// The base points of the seed and of the copies, when they decide about the boundary.
    fn markers(&self, sketch: &Sketch2D) -> Vec<[f64; 2]> {
        match self {
            Self::Circular(pattern) => base_points(pattern, sketch),
            Self::Rectangular(pattern) => base_points(&pattern.as_preview(), sketch),
        }
    }

    fn put(
        self,
        recipe: &SketchToolRecipe,
        sketch: &mut Sketch2D,
        ids: &mut RecipeIdAllocator,
    ) -> Result<Vec<SketchEntityId>, SketchCopyError> {
        match self {
            Self::Circular(pattern) => put_pattern(recipe, sketch, pattern, ids),
            Self::Rectangular(pattern) => put_pattern(recipe, sketch, pattern, ids),
        }
    }
}

fn base_points<I: Copy + Ord>(
    pattern: &impl PatternDefinition<I>,
    sketch: &Sketch2D,
) -> Vec<[f64; 2]> {
    let boundary = pattern.boundary();
    let used = boundary.filter(|it| it.mode == SketchPatternBoundaryMode::BasePoint);
    let Some(base) = used.and_then(|it| it.base_point) else {
        return Vec::new();
    };
    let copies = pattern.occurrences(sketch, false).into_iter();
    let copies = copies.map(|(_, place)| place.copy_of_point(base));
    std::iter::once(base).chain(copies).collect()
}

/// What the window shows for the open pattern tool.
#[derive(Debug, Default)]
pub(super) struct PatternPreview {
    pub copies: Option<Copies>,
    /// The copies that the pattern leaves out.
    pub skipped: Option<Copies>,
    pub regions: Vec<SketchPatternBoundaryRegion>,
    /// The base points of the copies.
    pub markers: Vec<[f64; 2]>,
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
    let without = |id| match is_grid(recipe.kind) {
        true => sketch.without_pattern::<_, SketchRectangularPatternDefinition>(id),
        false => sketch.without_pattern::<_, SketchCircularPatternDefinition>(id),
    };
    let seeds = edited_pattern(recipe).and_then(|id| without(id).ok());
    seeds.map_or(Cow::Borrowed(sketch), Cow::Owned)
}

pub(super) fn count_of(
    recipe: &SketchToolRecipe,
    field: &str,
    sheet: &ParameterSheet,
) -> Result<f64, DomainError> {
    let count = recipe.value(field, sheet)?;
    if (1.0..=MAXIMUM_COUNT).contains(&count) {
        return Ok(count);
    }
    Err(recipe.refused(&format!("a count in 1..={MAXIMUM_COUNT}, got {count}")))
}

/// The field with a value that no pattern can have.
pub(super) fn refused_value(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Option<&'static str> {
    match (is_placed(recipe), is_grid(recipe.kind)) {
        (false, _) => None,
        (true, true) => refused_grid(recipe, sheet),
        (true, false) => refused_turn(recipe, sheet),
    }
}

pub(super) fn pattern_of(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> Result<PatternShape, DomainError> {
    match is_grid(recipe.kind) {
        true => rectangular_of(recipe, sheet).map(PatternShape::Rectangular),
        false => circular_of(recipe, sketch, sheet).map(PatternShape::Circular),
    }
}

pub(super) fn suppressed<I: PatternIndex>(
    recipe: &SketchToolRecipe,
) -> Result<BTreeSet<I>, DomainError> {
    let raw = recipe.text(SUPPRESSED);
    let numbers = raw.split(',').filter(|part| !part.is_empty());
    let read: Option<_> = numbers.map(I::read).collect();
    let expected = || format!("numbers of copies as \"1,3\" or \"1:0,2:1\", got {raw:?}");
    read.ok_or_else(|| recipe.refused(&expected()))
}

pub(super) fn boundary_of(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Result<Option<SketchPatternBoundary>, DomainError> {
    let mut regions = regions_of(recipe)?.into_iter();
    let Some(region) = regions.next() else {
        return Ok(None);
    };
    let mode = mode_of(recipe)?;
    let base_point = base_point_of(recipe, sheet)?;
    if mode == SketchPatternBoundaryMode::BasePoint && base_point.is_none() {
        return Err(recipe.refused("a base point for the occurrences, got none"));
    }
    Ok(Some(SketchPatternBoundary {
        region,
        more_regions: regions.collect(),
        mode,
        base_point,
    }))
}

fn base_point_of(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Result<Option<[f64; 2]>, DomainError> {
    let base = Some(recipe.text(BASE)).filter(|raw| !raw.is_empty());
    base.map(|raw| recipe.position(raw, sheet)).transpose()
}

fn mode_of(recipe: &SketchToolRecipe) -> Result<SketchPatternBoundaryMode, DomainError> {
    let rule = inclusion(recipe);
    let mode = INCLUSIONS.iter().position(|name| *name == rule);
    let mode = mode.map(|number| MODES[number]);
    mode.ok_or_else(|| recipe.refused(&format!("one of {INCLUSIONS:?}, got {rule:?}")))
}

pub(super) fn regions_of(
    recipe: &SketchToolRecipe,
) -> Result<Vec<SketchPatternBoundaryRegion>, DomainError> {
    let raw = recipe.text(REGION);
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    let regions = serde_json::from_str(raw);
    regions.map_err(|cause| recipe.refused(&format!("boundary regions, got {raw:?}: {cause}")))
}

/// The copies for the present values. Values that are not complete give only the boundary.
pub(super) fn pattern_preview(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    sheet: &ParameterSheet,
) -> PatternPreview {
    let seeds = seed_sketch(recipe, sketch);
    let mut preview = PatternPreview {
        regions: regions_of(recipe).unwrap_or_default(),
        ..Default::default()
    };
    let pattern = is_placed(recipe).then(|| pattern_of(recipe, &seeds, sheet));
    if let Some(Ok(pattern)) = pattern {
        preview.copies = pattern.copies(&seeds, false);
        preview.skipped = pattern.copies(&seeds, true);
        preview.markers = pattern.markers(&seeds);
    }
    preview
}

/// The copies that the patterns of the sketch leave out, without the pattern `edited`.
pub(super) fn skipped_copies(sketch: &Sketch2D, edited: Option<SketchEntityId>) -> Vec<Copies> {
    let circles = sketch.circular_patterns().iter();
    let circles = circles.filter(|it| Some(it.id) != edited);
    let circles = circles.map(|it| sketch.pattern_copies(&it.definition, true));
    let grids = sketch.rectangular_patterns().iter();
    let grids = grids.filter(|it| Some(it.id) != edited);
    let grids = grids.map(|it| sketch.pattern_copies(&it.definition, true));
    let skipped = circles.chain(grids).filter_map(Result::ok);
    skipped.filter(|(_, ids)| !ids.is_empty()).collect()
}

/// Make the pattern of the recipe in the sketch, or change the pattern that the user edits.
pub(super) fn place_pattern(
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<ToolEdit, DomainError> {
    if let Some(field) = refused_value(recipe, ctx.parameters) {
        let value = recipe.text(field);
        return Err(recipe.refused(&format!("{field:?} in its range, got {value:?}")));
    }
    let seeds = seed_sketch(recipe, ctx.sketch);
    let pattern = pattern_of(recipe, &seeds, ctx.parameters)?;
    let made = pattern.put(recipe, ctx.sketch, ctx.ids);
    let entities = made
        .map_err(|cause| recipe.refused(&format!("geometry that a pattern can copy: {cause}")))?;
    Ok(ToolEdit {
        entities,
        sizes: Vec::new(),
    })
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
        let mut geometry = sketches.get(sketch).map_err(refused)?.geometry().clone();
        self.edit_sketch(values, &mut geometry, parameters, ids, None)?;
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

    /// The values of the pattern tool for an edit of the circular or rectangular pattern `id`;
    /// `None` when the sketch has no such pattern.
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
        let circles = sketch.circular_patterns().iter();
        let circles = circles.map(|it| (it.id, circular_recipe(&it.definition)));
        let grids = sketch.rectangular_patterns().iter();
        let grids = grids.map(|it| (it.id, rectangular_recipe(&it.definition)));
        let (_, mut recipe) = circles.chain(grids).find(|(own, _)| own.0 == id)?;
        recipe.fields.insert(EDITED.into(), id.to_string());
        Some(edit_values(&recipe))
    }
}

/// The values that a tool with a new recipe does not have.
fn edit_values(recipe: &SketchToolRecipe) -> Vec<(String, PanelValue)> {
    let has_axis = recipe.kind == SketchToolKind::CircularPattern;
    let is_used = |field: &str| match field {
        "entities" => true,
        "points" => has_axis,
        _ => recipe.fields.contains_key(field),
    };
    let values = recipe.to_values().into_iter();
    values.filter(|(field, _)| is_used(field)).collect()
}

fn put_pattern<I: Copy + Ord>(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
    pattern: impl PatternDefinition<I>,
    ids: &mut RecipeIdAllocator,
) -> Result<Vec<SketchEntityId>, SketchCopyError> {
    let is_associative = has_option(recipe, ASSOCIATIVE);
    let mut reserve = || ids.allocate().map(SketchEntityId);
    if let Some(id) = edited_pattern(recipe) {
        return sketch.edit_pattern(id, pattern, is_associative, &mut reserve);
    }
    if !is_associative {
        return sketch.add_pattern_copies(&pattern, &mut reserve);
    }
    let id = reserve().map_err(SketchCopyError::Identity)?;
    sketch.add_pattern(id, pattern, &mut reserve)
}

pub(super) fn write_boundary(
    recipe: &mut SketchToolRecipe,
    boundary: Option<&SketchPatternBoundary>,
) {
    let Some(boundary) = boundary else { return };
    let number = MODES.iter().position(|mode| *mode == boundary.mode);
    let rule = INCLUSIONS[number.unwrap_or_default()];
    let regions: Vec<_> = boundary.regions().collect();
    let regions = serde_json::to_string(&regions).unwrap_or_default();
    recipe.fields.insert(REGION.into(), regions);
    recipe.fields.insert(INCLUSION.into(), rule.into());
    if let Some(base) = boundary.base_point {
        recipe.fields.insert(BASE.into(), place_text(base));
    }
}

pub(super) fn place_text([x, y]: [f64; 2]) -> String {
    format!("{x} cm,{y} cm")
}

pub(super) fn as_switch(is_on: bool) -> String {
    if is_on { "on" } else { "off" }.into()
}

/// A number without the error of a change of the unit.
pub(super) fn rounded(value: f64) -> f64 {
    (value * SHOWN_STEPS).round() / SHOWN_STEPS
}

#[cfg(test)]
#[path = "pattern_shape_tests.rs"]
mod tests;
