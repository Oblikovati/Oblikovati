// SPDX-License-Identifier: GPL-2.0-only
//! Viewport pointer plus marker and included-curve marking/context menu for 3D Sketch Include Geometry.
use super::line_types::{GuiSpatialLastCommand, GuiSpatialLineState};
use super::types::GuiSpatialSketchAction;
use crate::{GuiShellAction, application::document_creation::workspaces::WorkspaceArea};
use imgui::{Ui, WindowFlags};

const PLUS_COLOR: [f32; 4] = [0.18, 0.90, 0.32, 1.0];
const PLUS_OFFSET: [f32; 2] = [14.0, 14.0];
const PLUS_ARM: f32 = 5.0;

/// Draw a green `+` marker beside the viewport pointer while Include Geometry is active.
pub(super) fn draw_plus_marker(ui: &Ui, line: &GuiSpatialLineState, area: WorkspaceArea) {
    if !line.include_geometry.active || !line.include_geometry.plus_marker {
        return;
    }
    let mouse = ui.io().mouse_pos;
    let cx = (mouse[0] + PLUS_OFFSET[0])
        .clamp(area.left + 12.0, (area.right - 12.0).max(area.left + 12.0));
    let cy = (mouse[1] + PLUS_OFFSET[1])
        .clamp(area.top + 12.0, (area.bottom - 12.0).max(area.top + 12.0));
    {
        let draw = ui.get_foreground_draw_list();
        draw.add_line([cx - PLUS_ARM, cy], [cx + PLUS_ARM, cy], PLUS_COLOR)
            .thickness(2.0)
            .build();
        draw.add_line([cx, cy - PLUS_ARM], [cx, cy + PLUS_ARM], PLUS_COLOR)
            .thickness(2.0)
            .build();
    }
    crate::widget_abi::window_position(ui, [cx + 6.0, cy - 8.0], imgui::Condition::Always);
    let flags = WindowFlags::NO_DECORATION
        | WindowFlags::ALWAYS_AUTO_RESIZE
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::NO_NAV
        | WindowFlags::NO_INPUTS
        | WindowFlags::NO_BACKGROUND;
    ui.window("##spatial-include-plus").flags(flags).build(|| {
        let _color = crate::widget_abi::push_style_color(ui, imgui::StyleColor::Text, PLUS_COLOR);
        ui.text("+");
    });
}

/// Draw the marking menu and context menu for a selected included curve.
/// Returns `true` when an included curve is selected and handled.
pub(super) fn draw_included_curve_context_menu(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let Some((sketch, curve)) = line.include_geometry.selected_curve else {
        return false;
    };
    // Marking menu entries: Delete, Undo, Construction, Finish 3D Sketch.
    if ui.menu_item("Delete") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::DeleteSelectedEntity,
        ));
    }
    if ui.menu_item("Undo") {
        actions.push(GuiShellAction::Undo);
    }
    if ui
        .menu_item_config("Construction")
        .selected(line.include_geometry.selected_curve_construction)
        .build()
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleConstruction,
        ));
    }
    if ui.menu_item("Finish 3D Sketch") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::Finish,
        ));
    }
    ui.separator();
    // Context menu entries.
    if matches!(
        line.last_command,
        GuiSpatialLastCommand::IncludeGeometry | GuiSpatialLastCommand::None
    ) && ui.menu_item("Repeat Include Geometry")
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::RepeatIncludeGeometry,
        ));
    }
    let _ = ui.menu_item("Select Other...");
    let _ = ui.menu_item("Copy");
    let _ = ui.menu_item("Edit 3D Sketch");
    if ui.menu_item("Delete Constraints") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::DeleteSelectedConstraints,
        ));
    }
    let _ = ui.menu_item("Insert Point");
    if ui.menu_item("Show All Constraints") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleShowConstraints(true),
        ));
    }
    if ui.menu_item("Show Constraints") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::StartShowConstraints,
        ));
    }
    if ui.menu_item("Properties...") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::OpenIncludedCurveProperties { sketch, curve },
        ));
    }
    if ui.menu_item("Measure") {
        actions.push(GuiShellAction::Inspect(
            crate::GuiInspectAction::StartMeasure,
        ));
    }
    if ui
        .menu_item_config("Break Link")
        .enabled(!line.include_geometry.selected_curve_link_broken)
        .build()
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::BreakIncludedCurveLink { sketch, curve },
        ));
    }
    let _ = ui.menu_item("Export Object");
    let _ = ui.menu_item("Find in Browser");
    let _ = ui.menu_item("Previous View");
    if ui.menu_item("Home View") {
        actions.push(GuiShellAction::Home);
    }
    let _ = ui.menu_item("Help Topics");
    true
}

/// Draw the Repeat <last command> entry for 3D Sketch context menus.
pub(super) fn draw_repeat_action(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) {
    match line.last_command {
        GuiSpatialLastCommand::Line if ui.menu_item("Repeat Line") => {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::RepeatLine,
            ));
        }
        GuiSpatialLastCommand::ArcThreePoint if ui.menu_item("Repeat Three Point Arc") => {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::RepeatArcThreePoint,
            ));
        }
        GuiSpatialLastCommand::ArcCenterPoint if ui.menu_item("Repeat Center Arc") => {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::RepeatArcCenterPoint,
            ));
        }
        GuiSpatialLastCommand::Bend if ui.menu_item("Repeat Bend") => {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::StartBend,
            ));
        }
        GuiSpatialLastCommand::Point if ui.menu_item("Repeat Point") => {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::RepeatPoint,
            ));
        }
        GuiSpatialLastCommand::Mirror if ui.menu_item("Repeat Mirror") => {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::RepeatMirror,
            ));
        }
        GuiSpatialLastCommand::Transform if ui.menu_item("Repeat 3D Transform") => {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::RepeatTransform,
            ));
        }
        GuiSpatialLastCommand::IncludeGeometry if ui.menu_item("Repeat Include Geometry") => {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::RepeatIncludeGeometry,
            ));
        }
        GuiSpatialLastCommand::ControlVertexSpline
            if ui.menu_item("Repeat Control Vertex Spline") =>
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::RepeatControlVertexSpline,
            ));
        }
        GuiSpatialLastCommand::InterpolationSpline
            if ui.menu_item("Repeat Interpolation Spline") =>
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::StartInterpolationSpline,
            ));
        }
        _ => {}
    }
}
