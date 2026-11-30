// SPDX-License-Identifier: GPL-2.0-only
//! Dynamic XYZ coordinate HUD fields and generic 3D Sketch context menu for Point authoring.
use super::line_types::GuiSpatialLineState;
use super::types::GuiSpatialSketchAction;
use crate::GuiShellAction;
use imgui::Ui;

/// Draw dynamic X, Y, and Z coordinate fields in millimeters inside the 3D sketch HUD window.
pub(super) fn draw_point_coord_fields(ui: &Ui, line: &GuiSpatialLineState) {
    let labels = ["X", "Y", "Z"];
    for (idx, axis) in labels.iter().enumerate() {
        let text = &line.point.coord_text[idx];
        let locked = line.point.coord_locked[idx];
        let value = if text.is_empty() {
            format!("{:.3} mm", line.point.coord_values_mm[idx])
        } else {
            text.clone()
        };
        let lock = if locked { " [Locked]" } else { "" };
        let active = if line.point.coord_focus as usize == idx {
            ">"
        } else {
            ""
        };
        ui.text(format!("{active}{axis}: {value}{lock}"));
    }
}

/// Draw the generic 3D Sketch context/marking menu when no entity is selected.
pub(super) fn draw_generic_spatial_menu(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) {
    if ui.menu_item("Line") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::StartLine,
        ));
    }
    if ui.menu_item("Point") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::StartPoint,
        ));
    }
    if ui
        .menu_item_config("Dynamic Dimension")
        .selected(line.dynamic_input_enabled)
        .build()
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleDynamicInput(!line.dynamic_input_enabled),
        ));
    }
    if ui
        .menu_item_config("Snap Object")
        .selected(line.snap_object)
        .build()
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleSnapObject(!line.snap_object),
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
    if ui.menu_item("Finish 3D Sketch") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::Finish,
        ));
    }
}
