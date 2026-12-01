// SPDX-License-Identifier: GPL-2.0-only
#[path = "owner_sketch_auto_dimension.rs"]
pub(crate) mod auto_dimension;
#[path = "owner_sketch_bridge_curve.rs"]
pub(crate) mod bridge_curve;
#[path = "owner_sketch_equation_curve.rs"]
pub(crate) mod equation_curve;
#[path = "owner_sketch_image.rs"]
pub(crate) mod sketch_image;
#[path = "owner_sketch_polygon.rs"]
pub(crate) mod sketch_polygon;
#[path = "owner_sketch_spline.rs"]
pub(crate) mod sketch_spline;
#[path = "owner_spline_placement.rs"]
pub(in crate::owner) mod spline_placement;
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
        Gui::SplineControlVertex => Tool::SplineControlVertex,
        Gui::CenterRectangle => Tool::CenterRectangle,
        Gui::ThreePointRectangle => Tool::ThreePointRectangle,
        Gui::ThreePointCenterRectangle => Tool::ThreePointCenterRectangle,
        Gui::SlotCenterToCenter => Tool::SlotCenterToCenter,
        Gui::SlotOverall => Tool::SlotOverall,
        Gui::SlotCenterPoint => Tool::SlotCenterPoint,
        Gui::SlotArc => Tool::SlotArc { options },
        Gui::SlotCenterPointArc => Tool::SlotCenterPointArc,
        Gui::Fillet
        | Gui::Chamfer
        | Gui::Text
        | Gui::GeometryText
        | Gui::BridgeCurve
        | Gui::Polygon
        | Gui::EquationCurve => {
            return Err(format!("{tool:?}: expected a point placement tool"));
        }
    })
}
fn gui_circular_accuracy(scale: f64) -> Result<CircumcircleOptions, String> {
    SketchConstructionPolicy::default()
        .in_working_units(scale)
        .map_err(|cause| cause.to_string())
}
pub(super) fn placement_failure_for(
    tool: Tool,
    cause: &str,
) -> Option<oblikovati_gui::GuiSketchPlacementFailure> {
    if tool == Tool::SlotOverall && cause.contains("expected length greater than width") {
        return Some(oblikovati_gui::GuiSketchPlacementFailure {
            title: "Create Slot by Overall Length".into(),
            message: "The corner points were coincident.".into(),
        });
    }
    None
}
impl<
    O: super::TransactionObserver,
    W: super::WorkspaceObserver,
    F: super::DocumentFiles,
    G: super::GuidSource,
    R: super::DocumentObserverFactory<Observer = O> + super::HeadInvalidation,
    S: super::DispatchWakeup,
> super::DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn dismiss_sketch_placement_failure_command(&mut self) -> Result<bool, String> {
        let Some(crate::sketch_tool::SketchToolState::Placement(tool)) = self.sketch_tool.as_mut()
        else {
            return Ok(false);
        };
        let generation = self
            .files
            .workspace()
            .session(tool.document)
            .map_err(|cause| cause.to_string())?
            .generation();
        tool.restart(generation);
        let prompt = tool.prompt();
        self.placement_notice(prompt);
        Ok(false)
    }
    pub(super) fn select_sketch_hud_field_command(&mut self, index: usize) -> Result<bool, String> {
        if let Some(crate::sketch_tool::SketchToolState::Placement(tool)) =
            self.sketch_tool.as_mut()
        {
            tool.select_hud_field(index);
        }
        Ok(false)
    }
    pub(super) fn record_placement_failure(
        &mut self,
        tool: &mut crate::placement_input::SketchPlacementState,
        cause: String,
    ) {
        if let Some(failure) = placement_failure_for(tool.tool, &cause) {
            tool.failure = Some(failure);
        } else {
            self.command_notice = Some(crate::DesktopCommandNotice::PlacementFailed { cause });
        }
    }
    /// Snap pointer placement onto the sketch origin when clicking its exact pixel.
    pub(super) fn placement_cursor_point(
        &self,
        tool: &crate::placement_input::SketchPlacementState,
        window: &dyn crate::HeadWindow,
        pixel: [i32; 2],
    ) -> Result<Option<[f64; 2]>, String> {
        if window.sketch_pixel(tool.plane, [0., 0.]).ok() == Some(pixel) {
            return Ok(Some([0., 0.]));
        }
        window.sketch_point(pixel, tool.plane)
    }
    /// Snap a sketch coordinate to the active document's X/Y grid increments when enabled.
    pub(super) fn snap_point_to_grid(&self, document: u64, point: [f64; 2]) -> [f64; 2] {
        if !self.sketch_options.snap_to_grid {
            return point;
        }
        let settings = self
            .files
            .workspace()
            .session(document)
            .ok()
            .map(|session| session.snapshot().effective_sketch_settings())
            .unwrap_or_else(oblikovati_model::sketch_settings::default_sketch_settings);
        [
            snap_grid_axis(point[0], settings.x_snap_spacing),
            snap_grid_axis(point[1], settings.y_snap_spacing),
        ]
    }
}

fn snap_grid_axis(value: f64, spacing: f64) -> f64 {
    if !value.is_finite() || !spacing.is_finite() || spacing <= 0.0 {
        return value;
    }
    let snapped = (value / spacing).round() * spacing;
    if snapped == 0.0 { 0.0 } else { snapped }
}
