// SPDX-License-Identifier: GPL-2.0-only
//! Customizable ribbon command identifiers and display labels.
use crate::{GuiSketchConstraint, GuiSketchTool, application::viewport_orientation::ZoomAction};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    Separator,
    Drawing2D,
    Pdf3D,
    ExportPdf3D,
    ZParallel,
    Sketches,
    Annotations,
    Tool(GuiSketchTool),
    Constraint(GuiSketchConstraint),
    Dimension,
    Measure,
    CancelSketch,
    FinishSketch,
    Zoom(ZoomAction),
}

const TOOL_IDS: &[(GuiSketchTool, &str)] = &[
    (GuiSketchTool::Line, "sketch-line"),
    (GuiSketchTool::MidpointLine, "sketch-midpoint-line"),
    (GuiSketchTool::Rectangle, "sketch-rectangle"),
    (GuiSketchTool::Circle, "sketch-circle"),
    (GuiSketchTool::Point, "sketch-point"),
    (GuiSketchTool::CenterPointArc, "sketch-center-arc"),
    (GuiSketchTool::Ellipse, "sketch-ellipse"),
    (GuiSketchTool::Fillet, "sketch-fillet"),
    (GuiSketchTool::Chamfer, "sketch-chamfer"),
    (GuiSketchTool::Text, "sketch-text"),
    (GuiSketchTool::GeometryText, "sketch-geometry-text"),
    (GuiSketchTool::CenterRectangle, "sketch-center-rectangle"),
    (
        GuiSketchTool::ThreePointRectangle,
        "sketch-three-point-rectangle",
    ),
    (
        GuiSketchTool::ThreePointCenterRectangle,
        "sketch-three-point-center-rectangle",
    ),
    (GuiSketchTool::ThreePointCircle, "sketch-three-point-circle"),
    (GuiSketchTool::TangentCircle, "sketch-tangent-circle"),
    (GuiSketchTool::ThreePointArc, "sketch-three-point-arc"),
    (GuiSketchTool::TangentArc, "sketch-tangent-arc"),
    (
        GuiSketchTool::SplineInterpolation,
        "sketch-spline-interpolation",
    ),
    (
        GuiSketchTool::SplineControlVertex,
        "sketch-spline-control-vertex",
    ),
    (GuiSketchTool::BridgeCurve, "sketch-bridge-curve"),
    (GuiSketchTool::Polygon, "sketch-polygon"),
    (
        GuiSketchTool::SlotCenterToCenter,
        "sketch-slot-center-to-center",
    ),
    (GuiSketchTool::SlotOverall, "sketch-slot-overall"),
    (GuiSketchTool::SlotCenterPoint, "sketch-slot-center-point"),
    (GuiSketchTool::SlotArc, "sketch-slot-arc"),
    (
        GuiSketchTool::SlotCenterPointArc,
        "sketch-slot-center-point-arc",
    ),
    (GuiSketchTool::EquationCurve, "sketch-equation-curve"),
];

const CONSTRAINT_IDS: &[(GuiSketchConstraint, &str)] = &[
    (GuiSketchConstraint::Horizontal, "constraint-horizontal"),
    (GuiSketchConstraint::Vertical, "constraint-vertical"),
    (GuiSketchConstraint::Coincident, "constraint-coincident"),
    (GuiSketchConstraint::Fix, "constraint-fix"),
    (GuiSketchConstraint::Parallel, "constraint-parallel"),
    (
        GuiSketchConstraint::Perpendicular,
        "constraint-perpendicular",
    ),
    (GuiSketchConstraint::Collinear, "constraint-collinear"),
    (GuiSketchConstraint::Equal, "constraint-equal"),
    (GuiSketchConstraint::Concentric, "constraint-concentric"),
    (GuiSketchConstraint::Tangent, "constraint-tangent"),
    (GuiSketchConstraint::Symmetric, "constraint-symmetric"),
    (GuiSketchConstraint::Smooth, "constraint-smooth"),
];

fn tool_id(tool: GuiSketchTool) -> &'static str {
    TOOL_IDS
        .iter()
        .find_map(|(candidate, id)| (*candidate == tool).then_some(*id))
        .unwrap_or("sketch-line")
}

fn constraint_id(constraint: GuiSketchConstraint) -> &'static str {
    CONSTRAINT_IDS
        .iter()
        .find_map(|(candidate, id)| (*candidate == constraint).then_some(*id))
        .unwrap_or("constraint-horizontal")
}

fn zoom_id(zoom: ZoomAction) -> &'static str {
    match zoom {
        ZoomAction::Zoom => "view-zoom",
        ZoomAction::All => "view-zoom-all",
        ZoomAction::Window => "view-zoom-window",
        ZoomAction::Selected => "view-zoom-selected",
    }
}

impl Command {
    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Separator => "separator",
            Self::Drawing2D => "drawing-2d",
            Self::Pdf3D => "pdf-3d",
            Self::ExportPdf3D => "export-pdf-3d",
            Self::ZParallel => "constraint-z-parallel",
            Self::Sketches => "sketch-visibility",
            Self::Annotations => "annotations-visibility",
            Self::Measure => "measure",
            Self::Dimension => "dimension",
            Self::CancelSketch => "sketch-cancel",
            Self::FinishSketch => "sketch-finish",
            Self::Zoom(zoom) => zoom_id(zoom),
            Self::Tool(tool) => tool_id(tool),
            Self::Constraint(constraint) => constraint_id(constraint),
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Separator => "<Separator>",
            Self::Drawing2D => "2-D Drawing",
            Self::Pdf3D => "3D PDF",
            Self::ExportPdf3D => "3D PDF Export",
            Self::ZParallel => "Z Parallel",
            Self::Sketches => "2D Sketches",
            Self::Annotations => "3D Annotations",
            Self::Tool(GuiSketchTool::Circle) => "Circle (Center Point)",
            Self::Tool(tool) => tool.label(),
            Self::Constraint(constraint) => constraint.label(),
            Self::Dimension => "Dimension",
            Self::Measure => "Measure",
            Self::CancelSketch => "Cancel Sketch",
            Self::FinishSketch => "Finish Sketch",
            Self::Zoom(zoom) => zoom.label(),
        }
    }
}
