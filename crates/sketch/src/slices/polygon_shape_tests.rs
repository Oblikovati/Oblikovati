// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::slices::{
    tool_panel::{build_tool_panel, panel_has_control},
    tool_session::SketchInteractiveTool,
};
use oblikovati_command_core::{InteractiveTool, ToolLaunchMode, ToolStepOutcome};

fn refusal(sides: &str) -> Option<Ordering> {
    let tool = SketchToolSlice::new(SketchToolKind::Polygon);
    let values = [(SIDES.to_owned(), PanelValue::Text(sides.into()))];
    tool.polygon_refusal(&values.into())
}

#[test]
fn a_polygon_has_from_three_to_120_sides() {
    let sides = ["2", "-4", "", "3.5", "3", "120", "121"];
    let few = Some(Ordering::Less);
    let wanted = [few, few, few, few, None, None, Some(Ordering::Greater)];
    assert_eq!(sides.map(refusal), wanted);
    let circle = SketchToolSlice::new(SketchToolKind::Circle);
    assert_eq!(circle.polygon_refusal(&Default::default()), None);
}

#[test]
fn the_panel_keeps_a_wrong_number_and_changes_the_mode() {
    let mode = ToolLaunchMode::Create;
    let mut tool = SketchInteractiveTool::new(SketchToolKind::Polygon, mode);
    let edits = [
        (SIDES, PanelValue::Expression("121".into())),
        (CIRCUMSCRIBED, PanelValue::Choice(MODES[1].into())),
    ];
    for (field, value) in edits {
        let step = tool.on_panel_edit(field, value);
        assert!(!matches!(step, ToolStepOutcome::Rejected { .. }), "{field}");
    }
    let values = tool.commit_values();
    assert_eq!(values[SIDES], PanelValue::Text("121".into()));
    assert_eq!(values[CIRCUMSCRIBED], PanelValue::Toggle(true));
}

#[test]
fn the_panel_shows_a_size_only_when_the_user_typed_it() {
    let mut recipe = SketchToolRecipe::new(SketchToolKind::Polygon);
    recipe.points.push("0,0".into());
    let shows = |recipe: &SketchToolRecipe| panel_has_control(&build_tool_panel(recipe), "primary");
    assert!(!shows(&recipe));
    recipe.fields.insert("primary".into(), "5 mm".into());
    assert!(shows(&recipe));
}
