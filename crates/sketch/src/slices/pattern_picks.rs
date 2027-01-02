// SPDX-License-Identifier: GPL-2.0-only
//! The clicks of Circular Pattern and Rectangular Pattern (#4430). A copy that the pattern leaves
//! out is not in the sketch, thus the tool looks for it at the place that it would have.

use super::{
    SketchToolSlice,
    pattern_region::region_at,
    pattern_shape::{pattern_of, regions_of, seed_sketch},
    pattern_stage::{
        BASE, DIRECTIONS, PatternPick, REGION, SUPPRESSED, end_pick, is_grid, is_pattern, next_pick,
    },
    tool_recipe::SketchToolRecipe,
};
use crate::{
    kernel::SketchKernelService,
    sketch::{PatternDefinition, Sketch2D, SketchEntityId, SketchPatternBoundaryRegion},
};
use oblikovati_command_core::PanelValue;
use oblikovati_parameters::ParameterSheet;
use std::collections::{BTreeMap, BTreeSet};

pub(super) type PanelValues = BTreeMap<String, PanelValue>;

/// A place on the sketch plane, and the reach of the click there.
type Click = ([f64; 2], f64);

impl SketchToolSlice {
    /// The fields of a pattern tool that a click changes; `None` for the other tools. A click on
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
pub(super) fn changes(before: PanelValues, mut after: PanelValues) -> Vec<(String, PanelValue)> {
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
    let (field, found) = match next_pick(recipe) {
        PatternPick::Geometry => return take_geometry(recipe, click, sketch),
        PatternPick::Axis => return take_axis(recipe, point_at(sketch, click)),
        PatternPick::Occurrence => return toggle_occurrence(recipe, click, (sketch, sheet)),
        PatternPick::Direction(number) => (DIRECTIONS[number].vector, direction_at(sketch, click)),
        PatternPick::Boundary => return take_boundary(recipe, region_at(sketch, click)),
        PatternPick::BasePoint => (BASE, base_at(recipe, (sketch, sheet), click)),
    };
    keep(recipe, field, found);
}

/// The unit vector of the line at the click. It goes to the right, or up for a vertical line, thus
/// it does not depend on the end that the user drew first.
fn direction_at(sketch: &Sketch2D, (at, radius): Click) -> Option<String> {
    let near = SketchKernelService::pick_all_near(sketch, at, radius).into_iter();
    let mut lines = near.filter_map(|found| sketch.line(found.entity).ok());
    let [from, to] = lines.next()?.endpoints;
    let [from, to] = [sketch.point(from).ok()?, sketch.point(to).ok()?].map(|end| end.position);
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    let length = dx.hypot(dy);
    let is_vertical = dx.abs() <= crate::tolerances::PARAMETRIC_TOL * length;
    let is_back = if is_vertical { dy < 0.0 } else { dx < 0.0 };
    let length = if is_back { -length } else { length };
    // An exact axis has no sign on its zero.
    Some(format!("{},{}", dx / length + 0.0, dy / length + 0.0))
}

fn take_boundary(recipe: &mut SketchToolRecipe, picked: Option<SketchPatternBoundaryRegion>) {
    if let Some(region) = picked {
        keep_region(recipe, region);
    }
}

/// Add the region to the ones of the recipe. The same region is there only one time.
pub(super) fn keep_region(recipe: &mut SketchToolRecipe, picked: SketchPatternBoundaryRegion) {
    let mut regions = regions_of(recipe).unwrap_or_default();
    if !regions.contains(&picked) {
        regions.push(picked);
    }
    keep(recipe, REGION, serde_json::to_string(&regions).ok());
}

/// The base point at the click. The copies of a grid have only the points of the seed.
fn base_at(
    recipe: &SketchToolRecipe,
    (sketch, sheet): (&Sketch2D, &ParameterSheet),
    click: Click,
) -> Option<String> {
    let [x, y] = match is_grid(recipe.kind) {
        true => seed_point_at(recipe, (sketch, sheet), click)?,
        false => point_at(sketch, click)?.1,
    };
    Some(format!("{x} cm,{y} cm"))
}

/// The nearest point of the seed. A different point can be at the same place, such as the origin,
/// thus this is no general pick.
fn seed_point_at(
    recipe: &SketchToolRecipe,
    (sketch, sheet): (&Sketch2D, &ParameterSheet),
    (at, radius): Click,
) -> Option<[f64; 2]> {
    let seed = recipe.resolve_entities(sheet).ok()?.into_iter();
    let points = sketch.defining_points_of(seed.map(|picked| picked.id.0));
    let points = points.into_iter().map(SketchEntityId);
    let places = points.filter_map(|id| Some(sketch.point(id).ok()?.position));
    let away = |place: &[f64; 2]| (place[0] - at[0]).hypot(place[1] - at[1]);
    let near = places.filter(|place| away(place) <= radius);
    near.min_by(|a, b| away(a).total_cmp(&away(b)))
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
    let has_no_axis = !is_grid(recipe.kind) && recipe.points.is_empty();
    let wants_axis = has_no_axis && !recipe.entities.is_empty();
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
    click: Click,
    (sketch, sheet): (&Sketch2D, &ParameterSheet),
) {
    let pattern = pattern_of(recipe, sketch, sheet);
    let toggled = pattern.ok().and_then(|it| it.toggled(sketch, click));
    if let Some(text) = toggled {
        recipe.fields.insert(SUPPRESSED.into(), text);
    }
}

/// The suppressed copies after a click on a copy, as a text. `None` when no copy is there.
pub(super) fn toggled_copies<I: PatternIndex>(
    pattern: &impl PatternDefinition<I>,
    sketch: &Sketch2D,
    click: Click,
) -> Option<String> {
    let picked = occurrence_at(pattern, click, sketch)?;
    let mut left_out = pattern.suppressed().clone();
    if !left_out.remove(&picked) {
        left_out.insert(picked);
    }
    Some(suppressed_text(&left_out))
}

/// The number of the copy at the click. The click goes back to the seed for each copy.
fn occurrence_at<I: PatternIndex>(
    pattern: &impl PatternDefinition<I>,
    (at, radius): Click,
    sketch: &Sketch2D,
) -> Option<I> {
    let mut places = pattern.places().into_iter();
    let picked = places.find(|(_, place)| {
        let near = SketchKernelService::pick_all_near(sketch, place.to_seed(at), radius);
        near.iter().any(|it| pattern.seed().contains(&it.entity))
    });
    picked.map(|(number, _)| number)
}

/// The number of a copy, as the recipe keeps it.
pub(super) trait PatternIndex: Copy + Ord {
    fn text(&self) -> String;
    fn read(text: &str) -> Option<Self>;
}

impl PatternIndex for u32 {
    fn text(&self) -> String {
        self.to_string()
    }

    fn read(text: &str) -> Option<Self> {
        text.parse().ok()
    }
}

/// The column and the row.
impl PatternIndex for [u32; 2] {
    fn text(&self) -> String {
        format!("{}:{}", self[0], self[1])
    }

    fn read(text: &str) -> Option<Self> {
        let (column, row) = text.split_once(':')?;
        Some([column.parse().ok()?, row.parse().ok()?])
    }
}

pub(super) fn suppressed_text<I: PatternIndex>(indices: &BTreeSet<I>) -> String {
    let numbers: Vec<String> = indices.iter().map(I::text).collect();
    numbers.join(",")
}

#[cfg(test)]
#[path = "pattern_picks_tests.rs"]
mod tests;
