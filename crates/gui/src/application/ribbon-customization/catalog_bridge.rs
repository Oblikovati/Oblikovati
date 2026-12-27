// SPDX-License-Identifier: GPL-2.0-only
//! Derive customizable ribbon commands from `CommandCatalog` plus UI-only chrome entries.

use super::Command;
use crate::{GuiSketchConstraint, GuiSketchTool, application::viewport_orientation::ZoomAction};
use oblikovati_command_core::CommandCatalog;

/// Return all distinct commands available for ribbon customization, seeded from `CommandCatalog`.
pub(super) fn all_commands() -> Vec<Command> {
    let catalog = CommandCatalog::with_canonical_defaults();
    let mut list = vec![Command::Separator];
    for desc in catalog.descriptors() {
        if let Some(cmd) = from_catalog_id(&desc.id) {
            push_unique(&mut list, cmd);
        }
    }
    for cmd in EXTRA_RIBBON_COMMANDS {
        push_unique(&mut list, cmd);
    }
    list
}

/// Resolve a persisted XML command identifier to its [`Command`] variant.
pub(super) fn from_xml_id(id: &str) -> Option<Command> {
    all_commands().into_iter().find(|item| item.id() == id)
}

fn push_unique(list: &mut Vec<Command>, cmd: Command) {
    if !list.contains(&cmd) {
        list.push(cmd);
    }
}

fn from_catalog_id(id: &str) -> Option<Command> {
    sketch_tool_from_id(id)
        .map(Command::Tool)
        .or_else(|| sketch_constraint_from_id(id).map(Command::Constraint))
        .or_else(|| session_or_view_from_id(id))
}

const SKETCH_TOOL_IDS: &[(&str, GuiSketchTool)] = &[
    ("Sketch.Line", GuiSketchTool::Line),
    ("Sketch.MidpointLine", GuiSketchTool::MidpointLine),
    ("Sketch.Spline", GuiSketchTool::SplineInterpolation),
    (
        "Sketch.Spline.ControlVertex",
        GuiSketchTool::SplineControlVertex,
    ),
    ("Sketch.BridgeCurve", GuiSketchTool::BridgeCurve),
    ("Sketch.Circle", GuiSketchTool::Circle),
    ("Sketch.Circle.ThreePoint", GuiSketchTool::ThreePointCircle),
    ("Sketch.Circle.Tangent", GuiSketchTool::TangentCircle),
    ("Sketch.Rectangle", GuiSketchTool::Rectangle),
    ("Sketch.Rectangle.Center", GuiSketchTool::CenterRectangle),
    (
        "Sketch.Rectangle.ThreePoint",
        GuiSketchTool::ThreePointRectangle,
    ),
    (
        "Sketch.Rectangle.ThreePointCenter",
        GuiSketchTool::ThreePointCenterRectangle,
    ),
    ("Sketch.Point", GuiSketchTool::Point),
    ("Sketch.Arc", GuiSketchTool::ThreePointArc),
    ("Sketch.ThreePointArc", GuiSketchTool::ThreePointArc),
    ("Sketch.Arc.CenterPoint", GuiSketchTool::CenterPointArc),
    ("Sketch.Arc.Tangent", GuiSketchTool::TangentArc),
    ("Sketch.Ellipse", GuiSketchTool::Ellipse),
    ("Sketch.Polygon", GuiSketchTool::Polygon),
    ("Sketch.Slot", GuiSketchTool::SlotCenterToCenter),
    ("Sketch.StraightSlot", GuiSketchTool::SlotCenterToCenter),
    ("Sketch.Slot.Overall", GuiSketchTool::SlotOverall),
    ("Sketch.Slot.CenterPoint", GuiSketchTool::SlotCenterPoint),
    ("Sketch.Slot.Arc", GuiSketchTool::SlotArc),
    (
        "Sketch.Slot.CenterPointArc",
        GuiSketchTool::SlotCenterPointArc,
    ),
    ("Sketch.Fillet", GuiSketchTool::Fillet),
    ("Sketch.Chamfer", GuiSketchTool::Chamfer),
    ("Sketch.Text", GuiSketchTool::Text),
];

fn sketch_tool_from_id(id: &str) -> Option<GuiSketchTool> {
    SKETCH_TOOL_IDS
        .iter()
        .find_map(|&(key, tool)| (key == id).then_some(tool))
}

fn sketch_constraint_from_id(id: &str) -> Option<GuiSketchConstraint> {
    use GuiSketchConstraint as C;
    Some(match id {
        "Sketch.Horizontal" | "Sketch.Constrain.Horizontal" => C::Horizontal,
        "Sketch.Vertical" | "Sketch.Constrain.Vertical" => C::Vertical,
        "Sketch.Coincident" | "Sketch.Constrain.Coincident" => C::Coincident,
        "Sketch.Fix" | "Sketch.Constrain.Fix" => C::Fix,
        "Sketch.Parallel" | "Sketch.Constrain.Parallel" => C::Parallel,
        "Sketch.Perpendicular" | "Sketch.Constrain.Perpendicular" => C::Perpendicular,
        "Sketch.Collinear" | "Sketch.Constrain.Collinear" => C::Collinear,
        "Sketch.Equal" | "Sketch.Constrain.Equal" => C::Equal,
        "Sketch.Concentric" | "Sketch.Constrain.Concentric" => C::Concentric,
        "Sketch.Tangent" | "Sketch.Constrain.Tangent" => C::Tangent,
        "Sketch.Symmetric" | "Sketch.Constrain.Symmetric" => C::Symmetric,
        "Sketch.Smooth" | "Sketch.Constrain.Smooth" => C::Smooth,
        _ => return None,
    })
}

fn session_or_view_from_id(id: &str) -> Option<Command> {
    Some(match id {
        "Inspect.Measure" => Command::Measure,
        "Sketch.Dimension" => Command::Dimension,
        "Sketch.Finish" => Command::FinishSketch,
        "View.Zoom" => Command::Zoom(ZoomAction::Zoom),
        "View.ZoomAll" => Command::Zoom(ZoomAction::All),
        "View.ZoomWindow" => Command::Zoom(ZoomAction::Window),
        "View.ZoomSelected" => Command::Zoom(ZoomAction::Selected),
        _ => return None,
    })
}

/// UI-only ribbon toggles and sketch variants without standalone `CommandVocabulary` entries.
const EXTRA_RIBBON_COMMANDS: [Command; 31] = [
    Command::Drawing2D,
    Command::Sketches,
    Command::Annotations,
    Command::Pdf3D,
    Command::ExportPdf3D,
    Command::Measure,
    Command::CancelSketch,
    Command::ZParallel,
    Command::Tool(GuiSketchTool::MidpointLine),
    Command::Tool(GuiSketchTool::SplineControlVertex),
    Command::Tool(GuiSketchTool::BridgeCurve),
    Command::Tool(GuiSketchTool::CenterPointArc),
    Command::Tool(GuiSketchTool::SlotOverall),
    Command::Tool(GuiSketchTool::SlotCenterPoint),
    Command::Tool(GuiSketchTool::SlotArc),
    Command::Tool(GuiSketchTool::SlotCenterPointArc),
    Command::Tool(GuiSketchTool::CenterRectangle),
    Command::Tool(GuiSketchTool::ThreePointRectangle),
    Command::Tool(GuiSketchTool::ThreePointCenterRectangle),
    Command::Tool(GuiSketchTool::ThreePointCircle),
    Command::Tool(GuiSketchTool::TangentCircle),
    Command::Tool(GuiSketchTool::ThreePointArc),
    Command::Tool(GuiSketchTool::TangentArc),
    Command::Constraint(GuiSketchConstraint::Horizontal),
    Command::Constraint(GuiSketchConstraint::Vertical),
    Command::Constraint(GuiSketchConstraint::Collinear),
    Command::Constraint(GuiSketchConstraint::Concentric),
    Command::Zoom(ZoomAction::Zoom),
    Command::Zoom(ZoomAction::All),
    Command::Zoom(ZoomAction::Window),
    Command::Zoom(ZoomAction::Selected),
];
