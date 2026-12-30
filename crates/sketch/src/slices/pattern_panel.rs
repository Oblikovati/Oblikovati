// SPDX-License-Identifier: GPL-2.0-only
//! The panels of Circular Pattern and Rectangular Pattern (#4430).

use super::{
    pattern_stage::{
        ANGLE, ASSOCIATIVE, AXIS, BASE_POINTS, BOUNDARY, COUNT, DIRECTIONS, DirectionFields,
        FITTED, INCLUSION, INCLUSIONS, PatternPick, REVERSE, SUPPRESS, SYMMETRIC, has_boundary,
        has_direction, has_option, inclusion, is_grid, is_pattern, is_placed, needs_base_point,
        next_pick, uses_base_point,
    },
    tool_fields::fields_for,
    tool_panel::{field_control, toggle},
    tool_recipe::SketchToolRecipe,
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec, SelectorKind};

pub(super) fn pattern_controls(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    let mut controls = vec![geometry_list(recipe)];
    match is_grid(recipe.kind) {
        true => controls.extend(grid_controls(recipe)),
        false => controls.extend(turn_controls(recipe)),
    }
    controls.extend([
        pick(recipe, (BOUNDARY, "Boundary"), PatternPick::Boundary),
        inclusion_choice(recipe),
        pick(recipe, (BASE_POINTS, "Base Points"), PatternPick::BasePoint),
        pick(recipe, (SUPPRESS, "Suppress"), PatternPick::Occurrence),
    ]);
    controls
}

/// The switch is on while the next click selects `wanted`.
fn pick(
    recipe: &SketchToolRecipe,
    (id, label): (&str, &str),
    wanted: PatternPick,
) -> PanelControlSpec {
    toggle(id, label, next_pick(recipe) == wanted)
}

fn option(recipe: &SketchToolRecipe, (id, label): (&str, &str)) -> PanelControlSpec {
    toggle(id, label, has_option(recipe, id))
}

fn turn_controls(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    let mut controls = vec![pick(recipe, (AXIS, "Axis"), PatternPick::Axis)];
    controls.extend(inputs(recipe, [COUNT, ANGLE]));
    let options = [
        (ASSOCIATIVE, "Associative"),
        (FITTED, "Fitted"),
        (SYMMETRIC, "Symmetric"),
        (REVERSE, "Reverse"),
    ];
    controls.extend(options.map(|it| option(recipe, it)));
    controls
}

fn grid_controls(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    let directions = DIRECTIONS.iter().enumerate();
    let mut controls: Vec<_> = directions
        .flat_map(|(number, direction)| direction_controls(recipe, number, direction))
        .collect();
    let options = [(ASSOCIATIVE, "Associative"), (FITTED, "Fitted")];
    controls.extend(options.map(|it| option(recipe, it)));
    controls
}

fn direction_controls(
    recipe: &SketchToolRecipe,
    number: usize,
    direction: &DirectionFields,
) -> Vec<PanelControlSpec> {
    let wanted = PatternPick::Direction(number);
    let mut controls = vec![pick(recipe, (direction.pick, direction.label), wanted)];
    controls.extend(inputs(recipe, [direction.count, direction.spacing]));
    controls.extend([direction.reverse, direction.symmetric].map(|it| option(recipe, it)));
    controls
}

fn inputs(recipe: &SketchToolRecipe, ids: [&str; 2]) -> Vec<PanelControlSpec> {
    let fields = fields_for(recipe.kind).iter();
    let shown = fields.filter(|field| ids.contains(&field.id));
    shown
        .map(|field| field_control(field, recipe.text(field.id).into()))
        .collect()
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

fn inclusion_choice(recipe: &SketchToolRecipe) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: INCLUSION.into(),
        label: "Include".into(),
        options: INCLUSIONS.map(str::to_owned).into(),
        selected: inclusion(recipe).into(),
        radio: true,
    }
}

/// The values need geometry and a place, and the rules of the boundary need a boundary.
pub(super) fn finish_pattern_panel(recipe: &SketchToolRecipe, spec: &mut PropertyPanelSpec) {
    if !is_pattern(recipe.kind) {
        return;
    }
    let is_placed = is_placed(recipe);
    match is_grid(recipe.kind) {
        true => enable_directions(recipe, spec),
        false => {
            spec.set_enabled(COUNT, is_placed);
            spec.set_enabled(ANGLE, is_placed);
        }
    }
    spec.set_enabled(SUPPRESS, is_placed);
    spec.set_enabled(INCLUSION, has_boundary(recipe));
    spec.set_enabled(BASE_POINTS, uses_base_point(recipe));
    spec.actions.can_ok = is_placed && !needs_base_point(recipe);
    spec.actions.can_apply = spec.actions.can_ok;
}

/// The values of a direction wait for its line.
fn enable_directions(recipe: &SketchToolRecipe, spec: &mut PropertyPanelSpec) {
    for direction in &DIRECTIONS {
        let is_set = has_direction(recipe, direction);
        let switches = [direction.reverse.0, direction.symmetric.0];
        for id in [direction.count, direction.spacing]
            .into_iter()
            .chain(switches)
        {
            spec.set_enabled(id, is_set);
        }
    }
}
