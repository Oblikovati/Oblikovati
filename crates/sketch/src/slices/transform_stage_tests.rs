// SPDX-License-Identifier: GPL-2.0-only

use crate::slices::{
    SketchToolKind, tool_recipe::SketchToolRecipe, tool_session::SketchInteractiveTool,
};
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec, PanelValue, ToolLaunchMode, ToolPick, ToolStepOutcome,
};

fn tool(kind: SketchToolKind) -> SketchInteractiveTool {
    SketchInteractiveTool::new(kind, ToolLaunchMode::Create)
}

fn pick(tool: &mut SketchInteractiveTool, id: &str, role: &str) -> ToolStepOutcome {
    let (id, role) = (id.into(), role.into());
    tool.on_viewport_pick(ToolPick::Entity { id, role })
}

fn press(tool: &mut SketchInteractiveTool, id: &str, on: bool) {
    let outcome = tool.on_panel_edit(id, PanelValue::Toggle(on));
    assert!(
        matches!(outcome, ToolStepOutcome::Continue { .. }),
        "{outcome:?}"
    );
}

fn controls(tool: &SketchInteractiveTool) -> Vec<PanelControlSpec> {
    let sections = tool.panel_spec().sections.into_iter();
    sections.flat_map(|section| section.controls).collect()
}

fn button_is_enabled(tool: &SketchInteractiveTool) -> bool {
    controls(tool).iter().any(|control| {
        matches!(control, PanelControlSpec::Button { id, enabled: true, .. } if id == "base_point")
    })
}

fn angle(tool: &SketchInteractiveTool) -> Option<String> {
    controls(tool)
        .into_iter()
        .find_map(|control| match control {
            PanelControlSpec::QuantityInput { expression, .. } => Some(expression),
            _ => None,
        })
}

#[test]
fn copy_takes_curves_until_the_button_ends_the_selection() {
    let mut copy = tool(SketchToolKind::Copy);
    assert!(copy.prompt().contains("geometry"));
    assert!(!button_is_enabled(&copy));
    pick(&mut copy, "4@1 cm,0 cm", "curve");
    pick(&mut copy, "4@2 cm,0 cm", "curve");
    pick(&mut copy, "5@1 cm,3 cm", "curve");
    assert_eq!(copy.recipe.entities, ["4@1 cm,0 cm", "5@1 cm,3 cm"]);
    assert!(copy.prompt().contains("geometry") && button_is_enabled(&copy));
    press(&mut copy, "base_point", true);
    assert_eq!(copy.prompt(), "Specify the base point");
    assert!(!button_is_enabled(&copy));
    pick(&mut copy, "5@1 cm,3 cm", "curve");
    assert_eq!(copy.recipe.points, ["1 cm,3 cm&5"]);
    assert_eq!(copy.prompt(), "Specify the destination");
    let placed = pick(&mut copy, "7", "point");
    assert!(
        matches!(placed, ToolStepOutcome::Committed { .. }),
        "{placed:?}"
    );
}

#[test]
fn the_optimization_ends_the_selection_with_the_first_curve() {
    for kind in [SketchToolKind::Copy, SketchToolKind::Rotate] {
        let mut tool = tool(kind);
        press(&mut tool, "optimize", true);
        pick(&mut tool, "4@1 cm,0 cm", "curve");
        assert!(!tool.prompt().contains("geometry"), "{}", tool.prompt());
    }
}

#[test]
fn undo_opens_the_selection_again() {
    let mut copy = tool(SketchToolKind::Copy);
    press(&mut copy, "optimize", true);
    pick(&mut copy, "4@1 cm,0 cm", "curve");
    copy.on_command_token(&oblikovati_command_core::CommandToken::Keyword(
        "Undo".into(),
    ));
    assert!(copy.recipe.entities.is_empty());
    assert_eq!(copy.prompt(), "Select sketch geometry to copy");
}

#[test]
fn enter_ends_the_selection_and_not_the_command() {
    let mut copy = tool(SketchToolKind::Copy);
    pick(&mut copy, "4@1 cm,0 cm", "curve");
    assert!(matches!(copy.on_enter(), ToolStepOutcome::Continue { .. }));
    assert_eq!(copy.prompt(), "Specify the base point");
}

/// Stretch-55: the button is available early, and a point without geometry is not a base point.
#[test]
fn a_base_point_without_geometry_opens_the_selection_of_stretch_again() {
    let mut stretch = tool(SketchToolKind::Stretch);
    for on_entity in [true, false] {
        assert!(button_is_enabled(&stretch));
        press(&mut stretch, "base_point", true);
        assert_eq!(stretch.prompt(), "Specify the base point");
        if on_entity {
            pick(&mut stretch, "7", "point");
        } else {
            stretch.on_viewport_pick(ToolPick::Point2D([3.0, 3.0]));
        }
        assert_eq!(stretch.prompt(), "Select sketch geometry to stretch");
        assert!(stretch.recipe.entities.is_empty() && stretch.recipe.points.is_empty());
    }
}

#[test]
fn rotate_asks_for_the_angle_after_the_center() {
    let mut rotate = tool(SketchToolKind::Rotate);
    pick(&mut rotate, "4@1 cm,0 cm", "curve");
    // The angle has its menu before the center, but the user cannot change it.
    assert_eq!(angle(&rotate).as_deref(), Some(""));
    let spec = rotate.panel_spec();
    assert!(!spec.actions.can_apply && spec.disabled_fields.contains("primary"));
    let step = pick(&mut rotate, "7", "point");
    assert!(matches!(step, ToolStepOutcome::Continue { .. }), "{step:?}");
    assert_eq!(angle(&rotate).as_deref(), Some("0"));
    assert!(rotate.panel_spec().actions.can_apply && rotate.dimension_input_focused());
    rotate.on_viewport_pick(ToolPick::Point2D([3.0, 3.0]));
    assert_eq!(rotate.recipe.points, ["#7"]);
    assert!(matches!(
        rotate.on_enter(),
        ToolStepOutcome::Committed { .. }
    ));
}

#[test]
fn the_state_of_the_steps_goes_through_the_values() {
    let mut copy = tool(SketchToolKind::Copy);
    press(&mut copy, "optimize", true);
    press(&mut copy, "clipboard", true);
    pick(&mut copy, "4@1 cm,0 cm", "curve");
    let again = SketchToolRecipe::from_values(SketchToolKind::Copy, &copy.commit_values());
    assert_eq!(again, copy.recipe);
}
