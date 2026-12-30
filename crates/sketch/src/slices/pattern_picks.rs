// SPDX-License-Identifier: GPL-2.0-only
//! The clicks of Circular Pattern (#4430). A copy that the pattern leaves out is not in the sketch,
//! thus the tool looks for it at the place of its turn.

use super::{
    SketchToolSlice,
    pattern_region::region_at,
    pattern_shape::{definition_of, seed_sketch},
    pattern_stage::{BASE, PatternPick, REGION, SUPPRESSED, end_pick, is_pattern, next_pick},
    tool_recipe::SketchToolRecipe,
};
use crate::{
    kernel::SketchKernelService,
    sketch::{Sketch2D, SketchCircularPatternDefinition, SketchEntityId, rotate_point},
};
use oblikovati_command_core::PanelValue;
use oblikovati_parameters::ParameterSheet;
use std::collections::{BTreeMap, BTreeSet};

type PanelValues = BTreeMap<String, PanelValue>;

/// A place on the sketch plane, and the reach of the click there.
type Click = ([f64; 2], f64);

impl SketchToolSlice {
    /// The fields of Circular Pattern that a click changes; `None` for the other tools. A click on
    /// a free place changes nothing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let pick = |kind| {
    ///     let click = ([1.0, 1.0], 0.1);
    ///     SketchToolSlice::new(kind).pattern_pick(&Default::default(), click, &Sketch2D::default(), &sheet)
    /// };
    /// assert_eq!(pick(SketchToolKind::Circle), None);
    /// assert_eq!(pick(SketchToolKind::CircularPattern), Some(Vec::new()));
    /// ```
    pub fn pattern_pick(
        &self,
        values: &PanelValues,
        click: ([f64; 2], f64),
        sketch: &Sketch2D,
        parameters: &ParameterSheet,
    ) -> Option<Vec<(String, PanelValue)>> {
        if !is_pattern(self.kind()) {
            return None;
        }
        let mut recipe = SketchToolRecipe::from_values(self.kind(), values);
        let before = recipe.to_values();
        let seeds = seed_sketch(&recipe, sketch);
        take_click(&mut recipe, click, (&seeds, parameters));
        Some(changes(before, recipe.to_values()))
    }
}

/// The fields that changed. A removed field is an empty field for the tool.
fn changes(before: PanelValues, mut after: PanelValues) -> Vec<(String, PanelValue)> {
    for id in before
        .keys()
        .filter(|id| !after.contains_key(*id))
        .cloned()
        .collect::<Vec<_>>()
    {
        after.insert(id, PanelValue::Text(String::new()));
    }
    after.retain(|id, value| before.get(id) != Some(value));
    after.into_iter().collect()
}

fn take_click(
    recipe: &mut SketchToolRecipe,
    click: Click,
    (sketch, sheet): (&Sketch2D, &ParameterSheet),
) {
    match next_pick(recipe) {
        PatternPick::Geometry => take_geometry(recipe, click, sketch),
        PatternPick::Axis => take_axis(recipe, point_at(sketch, click)),
        PatternPick::Boundary => {
            let region = region_at(sketch, click.0);
            let region = region.and_then(|it| serde_json::to_string(&it).ok());
            keep(recipe, REGION, region);
        }
        PatternPick::BasePoint => {
            let place = point_at(sketch, click).map(|(_, [x, y])| format!("{x} cm,{y} cm"));
            keep(recipe, BASE, place);
        }
        PatternPick::Occurrence => toggle_occurrence(recipe, click, (sketch, sheet)),
    }
}

/// Keep a picked value, and then select geometry again. A miss keeps the switch on.
fn keep(recipe: &mut SketchToolRecipe, field: &str, picked: Option<String>) {
    if let Some(picked) = picked {
        recipe.fields.insert(field.into(), picked);
        end_pick(recipe);
    }
}

fn take_axis(recipe: &mut SketchToolRecipe, point: Option<(String, [f64; 2])>) {
    if let Some((axis, _)) = point {
        recipe.points = vec![axis];
        end_pick(recipe);
    }
}

/// A curve is geometry. The first point after the geometry is the axis.
fn take_geometry(recipe: &mut SketchToolRecipe, (at, radius): Click, sketch: &Sketch2D) {
    let wants_axis = !recipe.entities.is_empty() && recipe.points.is_empty();
    let found = SketchKernelService::pick_nearest(sketch, at, radius);
    match found {
        Some(found) if found.curve.is_some() || !wants_axis => {
            toggle_seed(recipe, found.entity);
        }
        _ if wants_axis => take_axis(recipe, point_at(sketch, (at, radius))),
        _ => {}
    }
}

fn toggle_seed(recipe: &mut SketchToolRecipe, picked: SketchEntityId) {
    let id = picked.0.to_string();
    let before = recipe.entities.len();
    recipe
        .entities
        .retain(|seed| seed.split('@').next() != Some(&id));
    if recipe.entities.len() == before {
        recipe.entities.push(id);
    }
}

/// The nearest point of the sketch, or the origin, which each sketch has.
fn point_at(sketch: &Sketch2D, (at, radius): Click) -> Option<(String, [f64; 2])> {
    let near = SketchKernelService::pick_all_near(sketch, at, radius).into_iter();
    let mut points = near.filter_map(|found| sketch.point(found.entity).ok());
    if let Some(point) = points.next() {
        return Some((format!("#{}", point.id.0), point.position));
    }
    (at[0].hypot(at[1]) <= radius).then(|| ("0 cm,0 cm".to_owned(), [0.0; 2]))
}

/// Leave out the copy at the click, or restore it.
fn toggle_occurrence(
    recipe: &mut SketchToolRecipe,
    (at, radius): Click,
    (sketch, sheet): (&Sketch2D, &ParameterSheet),
) {
    let Ok(pattern) = definition_of(recipe, sketch, sheet) else {
        return;
    };
    let Some(picked) = occurrence_at(&pattern, (at, radius), sketch) else {
        return;
    };
    let mut left_out = pattern.suppressed;
    if !left_out.remove(&picked) {
        left_out.insert(picked);
    }
    let text = suppressed_text(&left_out);
    recipe.fields.insert(SUPPRESSED.into(), text);
}

/// The number of the copy at the click. The click turns back to the seed for each copy.
fn occurrence_at(
    pattern: &SketchCircularPatternDefinition,
    (at, radius): Click,
    sketch: &Sketch2D,
) -> Option<u32> {
    let is_there = |turn: f64| {
        let on_seed = rotate_point(at, pattern.center, -turn);
        let near = SketchKernelService::pick_all_near(sketch, on_seed, radius);
        near.iter().any(|it| pattern.seed.contains(&it.entity))
    };
    let mut angles = pattern.occurrence_angles().into_iter();
    angles
        .find(|(_, turn)| is_there(*turn))
        .map(|(number, _)| number)
}

pub(super) fn suppressed_text(indices: &BTreeSet<u32>) -> String {
    let numbers: Vec<String> = indices.iter().map(u32::to_string).collect();
    numbers.join(",")
}

#[cfg(test)]
#[path = "pattern_picks_tests.rs"]
mod tests;
