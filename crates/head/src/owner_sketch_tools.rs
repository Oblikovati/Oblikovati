// SPDX-License-Identifier: GPL-2.0-only
#[path = "owner_sketch_auto_dimension.rs"]
pub(crate) mod auto_dimension;
#[path = "owner_sketch_bridge_curve.rs"]
pub(crate) mod bridge_curve;
#[path = "owner_sketch_polygon.rs"]
pub(crate) mod sketch_polygon;
#[path = "owner_sketch_spline.rs"]
pub(crate) mod sketch_spline;
#[path = "owner_spline_placement.rs"]
mod spline_placement;
use crate::SketchPlacementTool as Tool;
use oblikovati_gui::GuiSketchTool as Gui;
use oblikovati_model::sketch::{CircumcircleOptions, SketchConstructionPolicy};
/// Select the existing placement engine; example: `gui_placement_tool(Gui::Circle, 1.)`.
pub(super) fn gui_placement_tool(tool: Gui, scale: f64) -> Result<Tool, String> {
    let options = gui_circular_accuracy(scale)?;
    Ok(match tool {
        Gui::ThreePointCircle => Tool::ThreePointCircle { options },
        Gui::TangentCircle => Tool::TangentCircle,
        Gui::ThreePointArc => Tool::ThreePointArc { options },
        Gui::TangentArc => Tool::TangentArc,
        Gui::Line => Tool::Line,
        Gui::MidpointLine => Tool::MidpointLine,
        Gui::Rectangle => Tool::Rectangle,
        Gui::Circle => Tool::Circle,
        Gui::Point => Tool::Point,
        Gui::CenterPointArc => Tool::CenterPointArc,
        Gui::Ellipse => Tool::Ellipse,
        Gui::SplineInterpolation => Tool::SplineInterpolation,
        Gui::CenterRectangle => Tool::CenterRectangle,
        Gui::ThreePointRectangle => Tool::ThreePointRectangle,
        Gui::ThreePointCenterRectangle => Tool::ThreePointCenterRectangle,
        Gui::SlotCenterToCenter => Tool::SlotCenterToCenter,
        Gui::Fillet | Gui::Chamfer | Gui::Text | Gui::BridgeCurve | Gui::Polygon => {
            return Err(format!("{tool:?}: expected a point placement tool"));
        }
    })
}
fn gui_circular_accuracy(scale: f64) -> Result<CircumcircleOptions, String> {
    SketchConstructionPolicy::default()
        .in_working_units(scale)
        .map_err(|cause| cause.to_string())
}
