// SPDX-License-Identifier: GPL-2.0-only
use super::super::{SketchToolSlice, tool_session::SketchInteractiveTool};
use super::*;
use crate::Sketch2D;
use oblikovati_command_core::{
    InteractiveTool, PanelValue, ToolLaunchMode, ToolPick, ToolStepOutcome,
};
use oblikovati_foundation::RecipeIdAllocator;
use oblikovati_parameters::ParameterSheet;

fn auto_tool() -> SketchInteractiveTool {
    SketchInteractiveTool::new(SketchToolKind::AutoDimension, ToolLaunchMode::Create)
}

/// Apply the values of the tool to a horizontal line of 40 mm with the number 3.
fn apply(tool: &SketchInteractiveTool) -> (Sketch2D, Vec<AddDimensionArgs>) {
    let mut sketch = Sketch2D::default();
    let ends = [SketchEntityId(1), SketchEntityId(2)];
    sketch.add_point(ends[0], [1.0, 1.0]).unwrap();
    sketch.add_point(ends[1], [5.0, 1.0]).unwrap();
    sketch.add_line(SketchEntityId(3), ends).unwrap();
    let mut ids = RecipeIdAllocator::restore(None, &[1, 2, 3]).unwrap();
    let sheet = ParameterSheet::new(Default::default());
    let slice = SketchToolSlice::new(SketchToolKind::AutoDimension);
    let made = slice.edit_sketch(&tool.commit_values(), &mut sketch, &sheet, &mut ids, None);
    (sketch, made.unwrap().1)
}

fn switch_off(tool: &mut SketchInteractiveTool, id: &str) {
    let outcome = tool.on_panel_edit(id, PanelValue::Toggle(false));
    assert!(
        matches!(outcome, ToolStepOutcome::Continue { .. }),
        "{outcome:?}"
    );
}

fn switches(tool: &SketchInteractiveTool) -> Vec<bool> {
    let sections = tool.panel_spec().sections.into_iter();
    let controls = sections.flat_map(|section| section.controls);
    let checked = controls.filter_map(|control| match control {
        PanelControlSpec::Toggle { checked, .. } => Some(checked),
        _ => None,
    });
    checked.collect()
}

#[test]
fn a_line_gets_its_direction_and_its_length() {
    let tool = auto_tool();
    assert_eq!(switches(&tool), [true, true]);
    let (sketch, sizes) = apply(&tool);
    assert_eq!(sketch.constraints().len(), 1);
    assert_eq!(sizes.len(), 1);
    assert_eq!(sizes[0].expression, "40 mm");
    assert_eq!(sizes[0].entities, Some(vec![1, 2]));
}

#[test]
fn each_switch_stops_its_additions() {
    let mut tool = auto_tool();
    switch_off(&mut tool, CONSTRAINTS);
    let (sketch, sizes) = apply(&tool);
    assert_eq!((sketch.constraints().len(), sizes.len()), (0, 1));
    switch_off(&mut tool, DIMENSIONS);
    let (sketch, sizes) = apply(&tool);
    assert_eq!((sketch.constraints().len(), sizes.len()), (0, 0));
}

#[test]
fn a_second_click_on_a_curve_leaves_it_out() {
    let mut tool = auto_tool();
    let click = || ToolPick::Entity {
        id: "3@2 cm,1 cm".into(),
        role: "curve".into(),
    };
    tool.on_viewport_pick(click());
    assert_eq!(tool.recipe.entities, ["3@2 cm,1 cm"]);
    tool.on_viewport_pick(click());
    assert!(tool.recipe.entities.is_empty());
}

#[test]
fn the_panel_has_apply_and_done() {
    let actions = auto_tool().panel_spec().actions;
    assert!(actions.can_apply && !actions.can_ok);
    assert_eq!(actions.cancel_label, "Done");
}
