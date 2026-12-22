// SPDX-License-Identifier: GPL-2.0-only
//! Actions that open one property panel.

use oblikovati_gui::{GuiShellAction, GuiSketchTool};

/// The command of the panel that `action` opens.
pub(super) fn panel_command(action: &GuiShellAction) -> Option<&'static str> {
    Some(match action {
        GuiShellAction::Command(id) => id,
        GuiShellAction::OpenAssemblyBom => "Assembly.BOM",
        GuiShellAction::OpenOffsetPlane => "WorkPlane.Offset",
        GuiShellAction::OpenExtrude => "Part.Extrude",
        GuiShellAction::OpenFillet => "Part.Fillet",
        GuiShellAction::OpenChamfer => "Part.Chamfer",
        GuiShellAction::OpenShellFeature => "Part.Shell",
        GuiShellAction::OpenMoveBody => "Part.MoveBodies",
        GuiShellAction::PlaceSketchTool(tool) => return sketch_tool_command(*tool),
        _ => return None,
    })
}

/// A variant that no panel can make has no command, thus the user gets a message and not
/// a different shape.
fn sketch_tool_command(tool: GuiSketchTool) -> Option<&'static str> {
    Some(match tool {
        GuiSketchTool::Line => "Sketch.Line",
        GuiSketchTool::Rectangle => "Sketch.Rectangle",
        GuiSketchTool::Circle => "Sketch.Circle",
        GuiSketchTool::Point => "Sketch.Point",
        GuiSketchTool::ThreePointArc => "Sketch.ThreePointArc",
        GuiSketchTool::Ellipse => "Sketch.Ellipse",
        GuiSketchTool::Fillet => "Sketch.Fillet",
        GuiSketchTool::Chamfer => "Sketch.Chamfer",
        GuiSketchTool::Text => "Sketch.Text",
        GuiSketchTool::SplineInterpolation => "Sketch.Spline",
        GuiSketchTool::Polygon => "Sketch.Polygon",
        GuiSketchTool::EquationCurve => "Sketch.EquationCurve",
        GuiSketchTool::SlotCenterToCenter => "Sketch.StraightSlot",
        _ => return None,
    })
}
