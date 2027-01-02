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
    use GuiSketchTool as Tool;
    Some(match tool {
        Tool::Line => "Sketch.Line",
        Tool::MidpointLine => "Sketch.MidpointLine",
        Tool::Rectangle => "Sketch.Rectangle",
        Tool::CenterRectangle => "Sketch.Rectangle.Center",
        Tool::ThreePointRectangle => "Sketch.Rectangle.ThreePoint",
        Tool::ThreePointCenterRectangle => "Sketch.Rectangle.ThreePointCenter",
        Tool::Circle => "Sketch.Circle",
        Tool::ThreePointCircle => "Sketch.Circle.ThreePoint",
        Tool::TangentCircle => "Sketch.Circle.Tangent",
        Tool::Point => "Sketch.Point",
        Tool::ThreePointArc => "Sketch.Arc",
        Tool::CenterPointArc => "Sketch.Arc.CenterPoint",
        Tool::TangentArc => "Sketch.Arc.Tangent",
        _ => return curve_or_slot_command(tool),
    })
}

fn curve_or_slot_command(tool: GuiSketchTool) -> Option<&'static str> {
    use GuiSketchTool as Tool;
    Some(match tool {
        Tool::Ellipse => "Sketch.Ellipse",
        Tool::Polygon => "Sketch.Polygon",
        Tool::EquationCurve => "Sketch.EquationCurve",
        _ => return edge_or_slot_command(tool),
    })
}

fn edge_or_slot_command(tool: GuiSketchTool) -> Option<&'static str> {
    use GuiSketchTool as Tool;
    Some(match tool {
        Tool::Fillet => "Sketch.Fillet",
        Tool::Chamfer => "Sketch.Chamfer",
        Tool::Text => "Sketch.Text",
        Tool::GeometryText => "Sketch.GeometryText",
        Tool::SplineInterpolation => "Sketch.Spline",
        Tool::SplineControlVertex => "Sketch.Spline.ControlVertex",
        Tool::BridgeCurve => "Sketch.BridgeCurve",
        Tool::SlotCenterToCenter => "Sketch.Slot",
        Tool::SlotOverall => "Sketch.Slot.Overall",
        Tool::SlotCenterPoint => "Sketch.Slot.CenterPoint",
        Tool::SlotArc => "Sketch.Slot.Arc",
        Tool::SlotCenterPointArc => "Sketch.Slot.CenterPointArc",
        _ => return None,
    })
}
