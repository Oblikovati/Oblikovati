// SPDX-License-Identifier: GPL-2.0-only
//! Right-click context menu for active sketch geometric constraint commands.
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction, GuiSketchConstraint};
use imgui::Ui;

const MENU_ID: &str = "##sketch-constraint-menu";

const ALL_CONSTRAINTS: [GuiSketchConstraint; 12] = [
    GuiSketchConstraint::Horizontal,
    GuiSketchConstraint::Vertical,
    GuiSketchConstraint::Coincident,
    GuiSketchConstraint::Fix,
    GuiSketchConstraint::Parallel,
    GuiSketchConstraint::Perpendicular,
    GuiSketchConstraint::Collinear,
    GuiSketchConstraint::Equal,
    GuiSketchConstraint::Concentric,
    GuiSketchConstraint::Tangent,
    GuiSketchConstraint::Symmetric,
    GuiSketchConstraint::Smooth,
];

/// Draw the right-click context menu while a geometric sketch constraint tool is active.
pub(crate) fn command_menu(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(choice) = state.active_sketch_constraint else {
        return;
    };
    if state.authoring != GuiAuthoringContext::Sketch || state.constraint_dialog.is_some() {
        return;
    }
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(MENU_ID);
    }
    let Some(_popup) = ui.begin_popup(MENU_ID) else {
        return;
    };
    if ui.is_key_pressed(imgui::Key::Escape) {
        ui.close_current_popup();
        return;
    }
    if ui.menu_item("Restart") {
        actions.push(GuiShellAction::ConstrainSketch(choice));
    }
    let _ = ui.menu_item("Show Constraints");
    ui.menu("Create Constraint", || {
        for constraint in ALL_CONSTRAINTS {
            if ui.menu_item(constraint.label()) {
                actions.push(GuiShellAction::ConstrainSketch(constraint));
            }
        }
    });
    if state.active_sketch_constraint_picks > 0 {
        let _ = ui.menu_item("Find In Browser");
    }
}
