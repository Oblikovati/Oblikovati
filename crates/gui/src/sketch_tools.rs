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
        match self {
            Self::Line => "Line",
            Self::MidpointLine => "Midpoint Line",
            Self::Rectangle => "Rectangle",
            Self::Circle => "Circle",
            Self::Point => "Point",
            Self::CenterPointArc => "Center Arc",
            Self::Ellipse => "Ellipse",
            Self::Fillet => "Fillet",
            Self::Chamfer => "Chamfer",
            Self::Text => "Text",
            Self::GeometryText => "Geometry Text",
            Self::CenterRectangle => "Center Rect.",
            Self::ThreePointRectangle => "3-Pt Rect.",
            Self::ThreePointCenterRectangle => "3-Pt Center Rect.",
            other => other.curve_or_slot_label(),
        }
    }

    fn curve_or_slot_label(self) -> &'static str {
        match self {
            Self::ThreePointCircle => "3-Point Circle",
            Self::TangentCircle => "Tangent Circle",
            Self::ThreePointArc => "3-Point Arc",
            Self::TangentArc => "Tangent Arc",
            Self::SplineInterpolation => "Spline",
            Self::SplineControlVertex => "Spline Control Vertex",
            Self::BridgeCurve => "Bridge Curve",
            Self::Polygon => "Polygon",
            Self::EquationCurve => "Equation Curve",
            Self::SlotCenterToCenter => "Slot",
            Self::SlotOverall => "Overall Slot",
            Self::SlotCenterPoint => "Center Point Slot",
            Self::SlotArc => "Three Point Arc Slot",
            Self::SlotCenterPointArc => "Center Point Arc Slot",
            _ => unreachable!(),
        }
    }
}
