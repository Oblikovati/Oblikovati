// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::slices::tool_panel::build_tool_panel;

const OPTIONS: [&str; 4] = [ASSOCIATIVE, FITTED, SYMMETRIC, REVERSE];

fn recipe() -> SketchToolRecipe {
    SketchToolRecipe::new(SketchToolKind::CircularPattern)
}

/// A recipe with one curve and an axis.
fn placed() -> SketchToolRecipe {
    let mut recipe = recipe();
    recipe.entities.push("5".into());
    recipe.points.push("0,0".into());
    recipe
}

fn is_enabled(recipe: &SketchToolRecipe, id: &str) -> bool {
    !build_tool_panel(recipe).disabled_fields.contains(id)
}

#[test]
fn the_values_and_ok_need_geometry_and_an_axis() {
    let empty = recipe();
    assert!(!is_enabled(&empty, COUNT) && !is_enabled(&empty, ANGLE));
    assert!(!build_tool_panel(&empty).actions.can_ok);
    let placed = placed();
    assert!(is_enabled(&placed, COUNT) && is_enabled(&placed, ANGLE));
    assert!(build_tool_panel(&placed).actions.can_ok);
}

#[test]
fn the_inclusion_rules_need_a_boundary() {
    let mut recipe = placed();
    assert!(!is_enabled(&recipe, INCLUSION));
    recipe.fields.insert(REGION.into(), "{}".into());
    assert!(is_enabled(&recipe, INCLUSION) && !is_enabled(&recipe, BASE_POINTS));
}

#[test]
fn base_points_wait_for_a_point_before_ok() {
    let mut recipe = placed();
    recipe.fields.insert(REGION.into(), "{}".into());
    recipe.fields.insert(INCLUSION.into(), INCLUSIONS[1].into());
    assert_eq!(next_pick(&recipe), PatternPick::BasePoint);
    assert!(pattern_prompt(&recipe).contains("base point"));
    assert!(!build_tool_panel(&recipe).actions.can_ok);
    recipe.fields.insert(BASE.into(), "1 cm,0 cm".into());
    assert_eq!(next_pick(&recipe), PatternPick::Geometry);
    assert!(build_tool_panel(&recipe).actions.can_ok);
}

#[test]
fn the_switches_for_the_clicks_exclude_each_other() {
    let mut recipe = placed();
    switch(&mut recipe, AXIS, true);
    assert_eq!(next_pick(&recipe), PatternPick::Axis);
    switch(&mut recipe, SUPPRESS, true);
    assert_eq!(next_pick(&recipe), PatternPick::Occurrence);
    switch(&mut recipe, SUPPRESS, false);
    assert_eq!(next_pick(&recipe), PatternPick::Geometry);
}

#[test]
fn associative_and_fitted_start_on() {
    let mut recipe = recipe();
    let state = |recipe: &SketchToolRecipe| OPTIONS.map(|id| has_option(recipe, id));
    assert_eq!(state(&recipe), [true, true, false, false]);
    for id in OPTIONS {
        let on = has_option(&recipe, id);
        switch(&mut recipe, id, !on);
    }
    assert_eq!(state(&recipe), [false, false, true, true]);
}

/// Each direction waits for its line, and OK needs only the first one (pattern-rectangular-55).
#[test]
fn the_values_of_a_direction_need_its_line() {
    let mut recipe = SketchToolRecipe::new(SketchToolKind::RectangularPattern);
    recipe.entities.push("5".into());
    let values = [COUNT, "primary", "rows", "secondary", "reverse2"];
    let enabled = |recipe: &SketchToolRecipe| values.map(|id| is_enabled(recipe, id));
    assert_eq!(enabled(&recipe), [false; 5]);
    assert!(!build_tool_panel(&recipe).actions.can_ok);
    recipe.fields.insert("direction1".into(), "1,0".into());
    assert_eq!(enabled(&recipe), [true, true, false, false, false]);
    assert!(build_tool_panel(&recipe).actions.can_ok);
}

#[test]
fn a_grid_has_directions_and_no_axis() {
    let grid = SketchToolKind::RectangularPattern;
    assert!(has_switch(grid, "pattern_direction2") && !has_switch(grid, AXIS));
    let mut recipe = SketchToolRecipe::new(grid);
    assert!(has_option(&recipe, ASSOCIATIVE) && !has_option(&recipe, FITTED));
    switch(&mut recipe, "pattern_direction2", true);
    assert_eq!(next_pick(&recipe), PatternPick::Direction(1));
}
