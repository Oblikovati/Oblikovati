// SPDX-License-Identifier: GPL-2.0-only
//! Circular Pattern and Rectangular Pattern (#4430): what the next click selects, and the switches.
//! The fields of the recipe keep the state, thus a preview, a commit, and an edit read the same
//! values.

use super::{SketchToolKind, tool_recipe::SketchToolRecipe, transform_stage::is_on};

/// The field with the switch that decides what the next click selects.
const PICKING: &str = "picking";
pub(super) const AXIS: &str = "pattern_axis";
pub(super) const BOUNDARY: &str = "pattern_boundary";
pub(super) const BASE_POINTS: &str = "pattern_base_points";
pub(super) const SUPPRESS: &str = "pattern_suppress";
pub(super) const ASSOCIATIVE: &str = "associative";
pub(super) const FITTED: &str = "fitted";
pub(super) const SYMMETRIC: &str = "symmetric";
pub(super) const REVERSE: &str = "reverse";
/// The boundary regions, as a JSON list.
pub(super) const REGION: &str = "region";
/// The rule for the copies at the boundary.
pub(super) const INCLUSION: &str = "inclusion";
/// The base point of the seed, as "x cm,y cm".
pub(super) const BASE: &str = "base";
/// The numbers of the suppressed copies, for example "1,3", or "1:0,2:1" with columns and rows.
pub(super) const SUPPRESSED: &str = "suppressed";
/// The pattern that the user edits.
pub(super) const EDITED: &str = "pattern";
pub(super) const COUNT: &str = "sides";
pub(super) const ANGLE: &str = "primary";
/// The rules in the order of the panel.
pub(super) const INCLUSIONS: [&str; 3] = [
    "Include Geometry",
    "Include Base Points",
    "Include Centroids",
];
const STATE_FIELDS: [&str; 6] = [PICKING, REGION, INCLUSION, BASE, SUPPRESSED, EDITED];

/// The names of the fields and switches of one direction of a rectangular pattern.
#[derive(Debug)]
pub(super) struct DirectionFields {
    /// The switch that lets the next click select the line.
    pub pick: &'static str,
    pub label: &'static str,
    /// The unit vector of the line, as "x,y".
    pub vector: &'static str,
    pub count: &'static str,
    pub spacing: &'static str,
    pub reverse: (&'static str, &'static str),
    pub symmetric: (&'static str, &'static str),
}

pub(super) const DIRECTIONS: [DirectionFields; 2] = [
    DirectionFields {
        pick: "pattern_direction1",
        label: "Direction 1",
        vector: "direction1",
        count: COUNT,
        spacing: "primary",
        reverse: (REVERSE, "Direction 1 Reverse"),
        symmetric: (SYMMETRIC, "Direction 1 Symmetric"),
    },
    DirectionFields {
        pick: "pattern_direction2",
        label: "Direction 2",
        vector: "direction2",
        count: "rows",
        spacing: "secondary",
        reverse: ("reverse2", "Direction 2 Reverse"),
        symmetric: ("symmetric2", "Direction 2 Symmetric"),
    },
];

/// What the next click selects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PatternPick {
    Geometry,
    Axis,
    /// The line of the direction with this number in [`DIRECTIONS`].
    Direction(usize),
    Boundary,
    BasePoint,
    Occurrence,
}

pub(super) fn is_pattern(kind: SketchToolKind) -> bool {
    kind == SketchToolKind::CircularPattern || is_grid(kind)
}

/// The copies are in columns and rows, and not about an axis.
pub(super) fn is_grid(kind: SketchToolKind) -> bool {
    kind == SketchToolKind::RectangularPattern
}

/// The switch lets the next click select something.
fn is_pick_switch(kind: SketchToolKind, id: &str) -> bool {
    let is_direction = DIRECTIONS.iter().any(|direction| direction.pick == id);
    match id {
        BOUNDARY | BASE_POINTS | SUPPRESS => true,
        AXIS => !is_grid(kind),
        _ => is_grid(kind) && is_direction,
    }
}

/// The tool has a switch with this name.
pub(super) fn has_switch(kind: SketchToolKind, id: &str) -> bool {
    let mut directions = DIRECTIONS.iter();
    let is_own = directions.any(|it| is_grid(kind) && (it.reverse.0 == id || it.symmetric.0 == id));
    let is_option = matches!(id, ASSOCIATIVE | FITTED | SYMMETRIC | REVERSE);
    is_pattern(kind) && (is_own || is_option || is_pick_switch(kind, id))
}

/// The tool keeps a text with this name that is not an input of the panel.
pub(super) fn has_state(kind: SketchToolKind, id: &str) -> bool {
    let is_vector = is_grid(kind) && DIRECTIONS.iter().any(|it| it.vector == id);
    is_pattern(kind) && (is_vector || STATE_FIELDS.contains(&id))
}

/// The switches for the clicks exclude each other.
pub(super) fn switch(recipe: &mut SketchToolRecipe, id: &str, on: bool) {
    let (field, state) = match is_pick_switch(recipe.kind, id) {
        true => (PICKING, if on { id } else { "" }),
        false => (id, if on { "on" } else { "off" }),
    };
    recipe.fields.insert(field.into(), state.into());
}

/// Associative is on until the user changes it, and also Fitted for the copies about an axis.
pub(super) fn has_option(recipe: &SketchToolRecipe, id: &str) -> bool {
    match id {
        ASSOCIATIVE => recipe.text(id) != "off",
        FITTED if !is_grid(recipe.kind) => recipe.text(id) != "off",
        _ => is_on(recipe, id),
    }
}

pub(super) fn uses_base_point(recipe: &SketchToolRecipe) -> bool {
    has_boundary(recipe) && recipe.text(INCLUSION) == INCLUSIONS[1]
}

pub(super) fn needs_base_point(recipe: &SketchToolRecipe) -> bool {
    uses_base_point(recipe) && recipe.text(BASE).is_empty()
}

pub(super) fn has_boundary(recipe: &SketchToolRecipe) -> bool {
    !recipe.text(REGION).is_empty()
}

pub(super) fn has_direction(recipe: &SketchToolRecipe, direction: &DirectionFields) -> bool {
    !recipe.text(direction.vector).is_empty()
}

/// The pattern has its geometry, and an axis or a direction.
pub(super) fn is_placed(recipe: &SketchToolRecipe) -> bool {
    let has_place = match is_grid(recipe.kind) {
        true => has_direction(recipe, &DIRECTIONS[0]),
        false => !recipe.points.is_empty(),
    };
    has_place && !recipe.entities.is_empty()
}

pub(super) fn next_pick(recipe: &SketchToolRecipe) -> PatternPick {
    let picking = recipe.text(PICKING);
    let direction = DIRECTIONS.iter().position(|it| it.pick == picking);
    match (picking, direction) {
        (_, Some(number)) => PatternPick::Direction(number),
        (AXIS, _) => PatternPick::Axis,
        (BOUNDARY, _) => PatternPick::Boundary,
        (SUPPRESS, _) => PatternPick::Occurrence,
        (BASE_POINTS, _) if uses_base_point(recipe) => PatternPick::BasePoint,
        _ if needs_base_point(recipe) => PatternPick::BasePoint,
        _ => PatternPick::Geometry,
    }
}

/// The clicks select geometry again.
pub(super) fn end_pick(recipe: &mut SketchToolRecipe) {
    recipe.fields.remove(PICKING);
}

/// The text of the status bar for the next pick.
pub(super) fn pattern_prompt(recipe: &SketchToolRecipe) -> &'static str {
    match next_pick(recipe) {
        PatternPick::Axis => "Select a point for the axis",
        PatternPick::Direction(_) => "Select a straight line for the direction",
        PatternPick::Boundary => "Select an area to fill with the pattern",
        PatternPick::BasePoint => "Select the base point of the occurrences",
        PatternPick::Occurrence => "Select an occurrence to suppress it or to restore it",
        PatternPick::Geometry => geometry_prompt(recipe),
    }
}

fn geometry_prompt(recipe: &SketchToolRecipe) -> &'static str {
    match (is_grid(recipe.kind), recipe.entities.is_empty()) {
        _ if is_placed(recipe) => "Select more geometry, or press Enter to finish",
        (true, true) => "Select sketch geometry for rectangular pattern",
        (true, false) => "Select more geometry, or press Direction 1",
        (false, true) => "Select sketch geometry and axis for circular pattern",
        (false, false) => "Select more geometry, or select a point for the axis",
    }
}

pub(super) fn inclusion(recipe: &SketchToolRecipe) -> &str {
    let chosen = recipe.text(INCLUSION);
    if chosen.is_empty() {
        INCLUSIONS[0]
    } else {
        chosen
    }
}

#[cfg(test)]
#[path = "pattern_stage_tests.rs"]
mod tests;
