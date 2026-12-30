// SPDX-License-Identifier: GPL-2.0-only
//! The methods of Chamfer, its values, and its corner (#4430).

use super::*;
use crate::slices::SketchToolSlice;
use oblikovati_command_core::{
    CommandSlice, InteractiveTool, PanelValue, ToolLaunchMode, ToolPick,
};
use oblikovati_foundation::RecipeIdAllocator;
use std::collections::BTreeMap;

/// Lines 4 (to the right) and 5 (up) of 2 cm from the corner point 1.
fn corner() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, at) in [(1, [0.0, 0.0]), (2, [2.0, 0.0]), (3, [0.0, 2.0])] {
        sketch.add_defining_point(SketchEntityId(id), at).unwrap();
    }
    for (id, end) in [(4, 2), (5, 3)] {
        let ends = [SketchEntityId(1), SketchEntityId(end)];
        sketch.add_line(SketchEntityId(id), ends).unwrap();
    }
    sketch
}

fn chamfer() -> Box<dyn InteractiveTool> {
    let slice = SketchToolSlice::new(SketchToolKind::Chamfer);
    let tool = slice.start_tool(ToolLaunchMode::Create).into_option();
    tool.expect("an interactive Chamfer")
}

fn choose(tool: &mut dyn InteractiveTool, method: usize) {
    drop(tool.on_panel_edit(METHOD, PanelValue::Choice(METHODS[method].into())));
}

fn quantities(tool: &dyn InteractiveTool) -> Vec<(String, String)> {
    let sections = tool.panel_spec().sections.into_iter();
    let quantity = |control| match control {
        PanelControlSpec::QuantityInput {
            label, expression, ..
        } => Some((label, expression)),
        _ => None,
    };
    let controls = sections.flat_map(|section| section.controls);
    controls.filter_map(quantity).collect()
}

fn shown(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = |(label, value): &(&str, &str)| ((*label).into(), (*value).into());
    rows.iter().map(owned).collect()
}

/// The number of lines and of dimensions after Chamfer with `values` on the picks `entities`.
fn cut(entities: [&str; 2], values: &[(&str, &str)]) -> Result<(usize, usize), DomainError> {
    let mut sketch = corner();
    let picks = entities.map(str::to_owned).into();
    let mut all = BTreeMap::from([("entities".to_owned(), PanelValue::Selection(picks))]);
    let text = |(id, value): &(&str, &str)| ((*id).into(), PanelValue::Text((*value).into()));
    all.extend(values.iter().map(text));
    let sheet = ParameterSheet::new(Default::default());
    let mut ids = RecipeIdAllocator::restore(Some(100), &[]).unwrap();
    let slice = SketchToolSlice::new(SketchToolKind::Chamfer);
    let (_, sizes) = slice.edit_sketch(&all, &mut sketch, &sheet, &mut ids, None)?;
    Ok((sketch.lines().len(), sizes.len()))
}

#[test]
fn each_method_shows_only_its_values() {
    let mut tool = chamfer();
    let distance = ("Distance", "2 mm");
    assert_eq!(quantities(&*tool), shown(&[distance]));
    choose(&mut *tool, 1);
    let second = ("Second distance", "2 mm");
    assert_eq!(quantities(&*tool), shown(&[distance, second]));
    choose(&mut *tool, 2);
    assert_eq!(quantities(&*tool), shown(&[distance, ("Angle", "45 deg")]));
    choose(&mut *tool, 0);
    assert_eq!(quantities(&*tool), shown(&[distance]));
}

#[test]
fn an_unknown_method_is_refused() {
    let mut recipe = SketchToolRecipe::new(SketchToolKind::Chamfer);
    let known = crate::slices::tool_fields::unknown_choice(recipe.kind, METHOD, "Three");
    assert_eq!(known, Some(METHODS));
    recipe.fields.insert("angle".into(), "30 deg".into());
    assert_eq!(method_of(&recipe), ChamferMethod::DistanceAngle);
}

#[test]
fn a_value_of_another_method_selects_that_method() {
    let mut tool = chamfer();
    choose(&mut *tool, 0);
    drop(tool.on_panel_edit(ANGLE, PanelValue::Expression("30 deg".into())));
    let expected = shown(&[("Distance", "2 mm"), ("Angle", "30 deg")]);
    assert_eq!(quantities(&*tool), expected);
}

#[test]
fn a_chamfer_can_be_longer_than_its_lines() {
    assert_eq!(cut(["4", "5"], &[("primary", "50 mm")]).unwrap(), (3, 2));
    assert!(cut(["4", "5"], &[("primary", "0")]).is_err());
}

#[test]
fn the_switch_leaves_the_dimensions_out() {
    let values = [("primary", "1 mm"), (CREATE_DIMENSIONS, "")];
    assert_eq!(cut(["4", "5"], &values).unwrap(), (3, 0));
}

#[test]
fn a_pick_on_the_corner_point_takes_both_lines() {
    let mut tool = chamfer();
    let corner = ToolPick::Entity {
        id: "1".into(),
        role: "point".into(),
    };
    drop(tool.on_viewport_pick(corner));
    let picked = tool.commit_values().remove("entities");
    assert_eq!(picked, Some(PanelValue::Selection(vec!["1".into(); 2])));
    assert_eq!(cut(["1", "1"], &[]).unwrap(), (3, 2));
    assert!(cut(["2", "2"], &[]).is_err(), "only one line ends there");
}

#[test]
fn a_value_that_is_not_positive_is_refused_only_in_its_method() {
    let sheet = ParameterSheet::new(Default::default());
    let mut recipe = SketchToolRecipe::new(SketchToolKind::Chamfer);
    recipe.fields.insert(PRIMARY.into(), "0".into());
    assert_eq!(refused_size(&recipe, &sheet), Some(PRIMARY));
    recipe.fields.insert(PRIMARY.into(), "1 mm".into());
    recipe.fields.insert(METHOD.into(), METHODS[0].into());
    recipe.fields.insert(SECONDARY.into(), "0".into());
    assert_eq!(refused_size(&recipe, &sheet), None);
    recipe.fields.insert(METHOD.into(), METHODS[1].into());
    assert_eq!(refused_size(&recipe, &sheet), Some(SECONDARY));
}
