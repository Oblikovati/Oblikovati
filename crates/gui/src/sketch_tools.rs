// SPDX-License-Identifier: GPL-2.0-only
/// A ribbon choice for an existing owner placement engine; numeric settings remain in that engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchTool {
    Line,
    MidpointLine,
    Rectangle,
    Circle,
    Point,
    CenterPointArc,
    Ellipse,
    Fillet,
    Chamfer,
    Text,
    GeometryText,
    CenterRectangle,
    ThreePointRectangle,
    ThreePointCenterRectangle,
    ThreePointCircle,
    TangentCircle,
    ThreePointArc,
    TangentArc,
    SplineInterpolation,
    SplineControlVertex,
    BridgeCurve,
    Polygon,
    EquationCurve,
    SlotCenterToCenter,
    SlotOverall,
    SlotCenterPoint,
    SlotArc,
    SlotCenterPointArc,
}
pub(crate) const SECONDARY_SKETCH_TOOLS: [GuiSketchTool; 6] = [
    GuiSketchTool::Circle,
    GuiSketchTool::Point,
    GuiSketchTool::CenterPointArc,
    GuiSketchTool::Ellipse,
    GuiSketchTool::CenterRectangle,
    GuiSketchTool::ThreePointRectangle,
];
const TOOL_LABELS: [&str; 28] = [
    "Line",
    "Midpoint Line",
    "Rectangle",
    "Circle",
    "Point",
    "Center Arc",
    "Ellipse",
    "Fillet",
    "Chamfer",
    "Text",
    "Geometry Text",
    "Center Rect.",
    "3-Pt Rect.",
    "3-Pt Center Rect.",
    "3-Point Circle",
    "Tangent Circle",
    "3-Point Arc",
    "Tangent Arc",
    "Spline",
    "Spline Control Vertex",
    "Bridge Curve",
    "Polygon",
    "Equation Curve",
    "Slot",
    "Overall Slot",
    "Center Point Slot",
    "Three Point Arc Slot",
    "Center Point Arc Slot",
];

const _: () = assert!(TOOL_LABELS.len() == GuiSketchTool::SlotCenterPointArc as usize + 1);

impl GuiSketchTool {
    /// The fuller name a dropdown has room for; example: `GuiSketchTool::Circle.menu_label()`.
    pub fn menu_label(self) -> &'static str {
        match self {
            Self::Circle => "Center Point Circle",
            Self::ThreePointRectangle => "Three Point Rectangle",
            Self::ThreePointCenterRectangle => "Three Point Center Rectangle",
            Self::ThreePointArc => "Three Point Arc",
            Self::TangentArc => "Tangent Arc",
            Self::SplineInterpolation => "Spline Interpolation",
            Self::SplineControlVertex => "Spline Control Vertex",
            Self::SlotCenterToCenter => "Center to Center Slot",
            Self::SlotOverall => "Overall Slot",
            Self::SlotCenterPoint => "Center Point Slot",
            Self::SlotArc => "Three Point Arc Slot",
            Self::SlotCenterPointArc => "Center Point Arc Slot",
            other => other.label(),
        }
    }
    /// Supply the compact ribbon caption; example: `GuiSketchTool::Circle.label()`.
    pub fn label(self) -> &'static str {
        TOOL_LABELS[self as usize]
    }
}
