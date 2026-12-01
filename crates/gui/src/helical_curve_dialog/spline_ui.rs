// SPDX-License-Identifier: GPL-2.0-only
//! Green completion control and spline/polygon/handle context menus for 3D Sketch Spline.
use super::line_types::GuiSpatialLineState;
use super::types::GuiSpatialSketchAction;
use crate::{GuiShellAction, application::document_creation::workspaces::WorkspaceArea};
use imgui::{StyleColor, Ui, WindowFlags};

const COMPLETE_WINDOW: &str = "##spatial-spline-complete";
const GREEN_BUTTON: [f32; 4] = [0.16, 0.72, 0.28, 1.0];
const GREEN_HOVER: [f32; 4] = [0.22, 0.84, 0.34, 1.0];

/// Draw a floating green completion control while placing a 3D spline with enough points.
pub(super) fn draw_spline_completion_control(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    if !line.spline.active || !line.spline.can_complete {
        return;
    }
    let pos = [
        (area.left + 120.0)
            .max(line.hud_pixel[0] as f32 + 18.0)
            .min((area.right - 140.0).max(area.left + 20.0)),
        (area.top + 80.0)
            .max(line.hud_pixel[1] as f32 + 44.0)
            .min((area.bottom - 60.0).max(area.top + 20.0)),
    ];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::Always);
    let flags = WindowFlags::NO_DECORATION
        | WindowFlags::ALWAYS_AUTO_RESIZE
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::NO_NAV;
    ui.window(COMPLETE_WINDOW).flags(flags).build(|| {
        let _bg = crate::widget_abi::push_style_color(ui, StyleColor::Button, GREEN_BUTTON);
        let _hov = crate::widget_abi::push_style_color(ui, StyleColor::ButtonHovered, GREEN_HOVER);
        if crate::widget_abi::button(ui, "OK##spatial-spline-ok", [42., 24.]) {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::CompleteSpline,
            ));
        }
    });
}

/// Draw context/marking menu for selected spline handle constraint, spline handle,
/// control-polygon segment, or spline curve (CV or Interpolation).
/// Returns `true` when one of these spline-specific targets was handled.
pub(super) fn draw_spline_context_menu(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
    draw_common: impl FnOnce(&Ui, &GuiSpatialLineState, &mut Vec<GuiShellAction>),
) -> bool {
    if line.spline.selected_handle_constraint.is_some() {
        if ui.menu_item("Hide") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::HideSelectedConstraint,
            ));
        }
        if ui.menu_item("Delete") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::DeleteSelectedEntity,
            ));
        }
        if ui.menu_item("Show All Constraints") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleShowConstraints(true),
            ));
        }
        if ui.menu_item("Hide All Constraints") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleShowConstraints(false),
            ));
        }
        return true;
    }
    if line.spline.selected_handle.is_some() {
        if ui.menu_item_config("Construction").selected(true).build() {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleConstruction,
            ));
        }
        if ui.menu_item("Finish 3D Sketch") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::Finish,
            ));
        }
        draw_common(ui, line, actions);
        return true;
    }
    if line.spline.selected_polygon_segment.is_some() {
        super::include_geometry_ui::draw_repeat_action(ui, line, actions);
        let _ = ui.menu_item_config("Construction").selected(true).build();
        if ui.menu_item("Finish 3D Sketch") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::Finish,
            ));
        }
        if ui.menu_item("Insert Vertex") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::InsertSplineVertex,
            ));
        }
        if ui
            .menu_item_config("Polygon Visibility")
            .selected(true)
            .build()
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleSelectedSplinePolygonVisibility,
            ));
        }
        draw_common(ui, line, actions);
        return true;
    }
    if line.selected_spline.is_some() {
        super::include_geometry_ui::draw_repeat_action(ui, line, actions);
        if ui
            .menu_item_config("Construction")
            .selected(line.selected_spline_construction)
            .build()
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleConstruction,
            ));
        }
        if ui
            .menu_item_config("Display Curvature")
            .selected(line.selected_spline_curvature)
            .build()
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleSelectedSplineCurvature,
            ));
        }
        if ui.menu_item("Delete") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::DeleteSelectedEntity,
            ));
        }
        if ui.menu_item("Undo") {
            actions.push(GuiShellAction::Undo);
        }
        if ui.menu_item("Finish 3D Sketch") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::Finish,
            ));
        }
        if line.spline.selected_spline_is_interpolation {
            if ui.menu_item("Convert to CV Spline") {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ConvertSelectedSpline,
                ));
            }
            let _ = ui.menu_item("Fit Method");
            if ui.menu_item("Insert Point") {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::InsertSplineVertex,
                ));
            }
            let _ = ui.menu_item("Spline Tension");
        } else {
            if ui.menu_item("Convert to Interpolation") {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ConvertSelectedSpline,
                ));
            }
            if ui.menu_item("Insert Vertex") {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::InsertSplineVertex,
                ));
            }
            if ui
                .menu_item_config("Polygon Visibility")
                .selected(line.selected_spline_polygon_visible)
                .build()
            {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ToggleSelectedSplinePolygonVisibility,
                ));
            }
        }
        draw_common(ui, line, actions);
        return true;
    }
    false
}
