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
        let line_text = format!("{active}{axis}: {value}{lock}");
        ui.text(&line_text);
        crate::accessibility::record_last_item(
            ui,
            crate::GuiAccessibleRole::StaticText,
            &line_text,
            true,
        );
    }
}

/// Draw the generic 3D Sketch context/marking menu when no entity is selected.
pub(super) fn draw_generic_spatial_menu(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) {
    if crate::accessibility::menu_item(ui, "Line") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::StartLine,
        ));
    }
    if crate::accessibility::menu_item(ui, "Point") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::StartPoint,
        ));
    }
    if crate::accessibility::menu_item_selected(ui, "Dynamic Dimension", line.dynamic_input_enabled)
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleDynamicInput(!line.dynamic_input_enabled),
        ));
    }
    if crate::accessibility::menu_item_selected(ui, "Snap Object", line.snap_object) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleSnapObject(!line.snap_object),
        ));
    }
    if crate::accessibility::menu_item(ui, "Show All Constraints") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleShowConstraints(true),
        ));
    }
    if crate::accessibility::menu_item(ui, "Hide All Constraints") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleShowConstraints(false),
        ));
    }
    if crate::accessibility::menu_item(ui, "Finish 3D Sketch") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::Finish,
        ));
    }
}
