// SPDX-License-Identifier: GPL-2.0-only
//! Circular Pattern (#4430): what its next click selects, its switches, and its panel. The fields
//! of the recipe keep the state, thus a preview, a commit, and an edit read the same values.

use super::{
    SketchToolKind,
    tool_fields::fields_for,
    tool_panel::{field_control, toggle},
    tool_recipe::SketchToolRecipe,
    transform_stage::is_on,
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec, SelectorKind};

/// The field with the switch that decides what the next click selects.
const PICKING: &str = "picking";
const AXIS: &str = "pattern_axis";
const BOUNDARY: &str = "pattern_boundary";
const BASE_POINTS: &str = "pattern_base_points";
const SUPPRESS: &str = "pattern_suppress";
pub(super) const ASSOCIATIVE: &str = "associative";
pub(super) const FITTED: &str = "fitted";
pub(super) const SYMMETRIC: &str = "symmetric";
pub(super) const REVERSE: &str = "reverse";
/// The boundary region, as JSON.
pub(super) const REGION: &str = "region";
/// The rule for the copies at the boundary.
pub(super) const INCLUSION: &str = "inclusion";
/// The base point of the seed, as "x cm,y cm".
pub(super) const BASE: &str = "base";
/// The numbers of the suppressed copies, for example "1,3".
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
const PICK_SWITCHES: [&str; 4] = [AXIS, BOUNDARY, BASE_POINTS, SUPPRESS];
const OPTIONS: [(&str, &str); 4] = [
    (ASSOCIATIVE, "Associative"),
    (FITTED, "Fitted"),
    (SYMMETRIC, "Symmetric"),
    (REVERSE, "Reverse"),
];
const STATE_FIELDS: [&str; 6] = [PICKING, REGION, INCLUSION, BASE, SUPPRESSED, EDITED];

/// What the next click selects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PatternPick {
    Geometry,
    Axis,
    Boundary,
    BasePoint,
    Occurrence,
}

pub(super) fn is_pattern(kind: SketchToolKind) -> bool {
    kind == SketchToolKind::CircularPattern
}

/// The tool has a switch with this name.
pub(super) fn has_switch(kind: SketchToolKind, id: &str) -> bool {
    let is_option = OPTIONS.iter().any(|(option, _)| *option == id);
    is_pattern(kind) && (is_option || PICK_SWITCHES.contains(&id))
}

/// The tool keeps a text with this name that is not an input of the panel.
pub(super) fn has_state(kind: SketchToolKind, id: &str) -> bool {
    is_pattern(kind) && STATE_FIELDS.contains(&id)
}

/// The switches for the clicks exclude each other.
pub(super) fn switch(recipe: &mut SketchToolRecipe, id: &str, on: bool) {
    let (field, state) = match PICK_SWITCHES.contains(&id) {
        true => (PICKING, if on { id } else { "" }),
        false => (id, if on { "on" } else { "off" }),
    };
    recipe.fields.insert(field.into(), state.into());
}

/// Associative and Fitted are on until the user changes them.
pub(super) fn has_option(recipe: &SketchToolRecipe, id: &str) -> bool {
    match id {
        ASSOCIATIVE | FITTED => recipe.text(id) != "off",
        _ => is_on(recipe, id),
    }
}

fn uses_base_point(recipe: &SketchToolRecipe) -> bool {
    has_boundary(recipe) && recipe.text(INCLUSION) == INCLUSIONS[1]
}

fn needs_base_point(recipe: &SketchToolRecipe) -> bool {
    uses_base_point(recipe) && recipe.text(BASE).is_empty()
}

fn has_boundary(recipe: &SketchToolRecipe) -> bool {
    !recipe.text(REGION).is_empty()
}

pub(super) fn next_pick(recipe: &SketchToolRecipe) -> PatternPick {
    match recipe.text(PICKING) {
        AXIS => PatternPick::Axis,
        BOUNDARY => PatternPick::Boundary,
        SUPPRESS => PatternPick::Occurrence,
        BASE_POINTS if uses_base_point(recipe) => PatternPick::BasePoint,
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
        PatternPick::Boundary => "Select a closed region for the boundary",
        PatternPick::BasePoint => "Select the base point of the occurrences",
        PatternPick::Occurrence => "Select an occurrence to suppress it or to restore it",
        PatternPick::Geometry if recipe.entities.is_empty() => {
            "Select sketch geometry and axis for circular pattern"
        }
        PatternPick::Geometry if recipe.points.is_empty() => {
            "Select more geometry, or select a point for the axis"
        }
        PatternPick::Geometry => "Select more geometry, or press Enter to finish",
    }
}

pub(super) fn pattern_controls(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    let pick = |id, label, wanted| toggle(id, label, next_pick(recipe) == wanted);
    let mut controls = vec![geometry_list(recipe), pick(AXIS, "Axis", PatternPick::Axis)];
    let fields = fields_for(recipe.kind).iter();
    controls.extend(fields.map(|field| field_control(field, recipe.text(field.id).into())));
    let options = OPTIONS.iter();
    controls.extend(options.map(|(id, label)| toggle(id, label, has_option(recipe, id))));
    controls.extend([
        pick(BOUNDARY, "Boundary", PatternPick::Boundary),
        inclusion_choice(recipe),
        pick(BASE_POINTS, "Base Points", PatternPick::BasePoint),
        pick(SUPPRESS, "Suppress", PatternPick::Occurrence),
    ]);
    controls
}

fn geometry_list(recipe: &SketchToolRecipe) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: "entities".into(),
        label: "Geometry".into(),
        kind: SelectorKind::SketchEntity,
        min_count: 1,
        max_count: None,
        selected_count: recipe.entities.len(),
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

fn inclusion_choice(recipe: &SketchToolRecipe) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: INCLUSION.into(),
        label: "Include".into(),
        options: INCLUSIONS.map(str::to_owned).into(),
        selected: inclusion(recipe).into(),
        radio: true,
    }
}

/// The values need geometry and an axis, and the rules of the boundary need a boundary.
pub(super) fn finish_pattern_panel(recipe: &SketchToolRecipe, spec: &mut PropertyPanelSpec) {
    if !is_pattern(recipe.kind) {
        return;
    }
    let is_placed = !recipe.entities.is_empty() && !recipe.points.is_empty();
    for id in [COUNT, ANGLE, SUPPRESS] {
        spec.set_enabled(id, is_placed);
    }
    spec.set_enabled(INCLUSION, has_boundary(recipe));
    spec.set_enabled(BASE_POINTS, uses_base_point(recipe));
    spec.actions.can_ok = is_placed && !needs_base_point(recipe);
    spec.actions.can_apply = spec.actions.can_ok;
}

#[cfg(test)]
#[path = "pattern_stage_tests.rs"]
mod tests;
