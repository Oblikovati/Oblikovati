// SPDX-License-Identifier: GPL-2.0-only
//! Pins the sketch command-ID dispatch after the catalog moved to lookup tables (PR #4374).

use oblikovati_gui::{
    GuiDimensionAction, GuiShellAction as A, GuiSketchConstraint, GuiSketchTool,
    GuiSketchTrimAction,
};

#[test]
fn sketch_tool_ids_and_aliases_resolve_to_the_same_tool() {
    for (id, tool) in [
        ("Sketch.Line", GuiSketchTool::Line),
        ("sketch-line", GuiSketchTool::Line),
        ("Sketch.StraightSlot", GuiSketchTool::SlotCenterToCenter),
        ("sketch-chamfer", GuiSketchTool::Chamfer),
    ] {
        assert_eq!(
            A::from_command_id(id),
            Some(A::PlaceSketchTool(tool)),
            "{id}"
        );
    }
}

#[test]
fn sketch_constraint_session_and_modify_ids_resolve() {
    assert_eq!(
        A::from_command_id("constraint-perpendicular"),
        Some(A::ConstrainSketch(GuiSketchConstraint::Perpendicular))
    );
    assert_eq!(
        A::from_command_id("Sketch.Smooth"),
        Some(A::ConstrainSketch(GuiSketchConstraint::Smooth))
    );
    assert_eq!(
        A::from_command_id("dimension"),
        Some(A::Dimension(GuiDimensionAction::Start))
    );
    assert_eq!(A::from_command_id("Sketch.Finish"), Some(A::FinishSketch));
    assert_eq!(
        A::from_command_id("Sketch.Trim"),
        Some(A::SketchTrim(GuiSketchTrimAction::Start))
    );
    assert_eq!(A::from_command_id("Sketch.NoSuchTool"), None);
}
