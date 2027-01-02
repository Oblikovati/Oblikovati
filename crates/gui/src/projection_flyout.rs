// SPDX-License-Identifier: GPL-2.0-only
//! The button Project Geometry, with the other Project commands below its arrow (#4430).

use crate::{
    GuiCommandState, GuiShellAction, accessible_controls::AccessibleControls,
    icons::GuiRibbonIcons, ribbon_split,
};
use imgui::Ui;

const POPUP: &str = "##projection-choices";
const COMMANDS: [(&str, &str); 3] = [
    ("Project Geometry", "Sketch.ProjectGeometry"),
    ("Project Cut Edges", "Sketch.ProjectCutEdges"),
    ("Project to 3D Sketch", "Sketch.ProjectTo3DSketch"),
];

/// `size` is for the button; its arrow is beside it.
pub(crate) fn projection_button(
    ui: &Ui,
    state: &GuiCommandState,
    size: [f32; 2],
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (label, command) = COMMANDS[0];
    let action = GuiShellAction::Command(command);
    let enabled = action.dispatchable(state);
    icons.command_button(ui, label, action, state, size, actions);
    let disabled = ui.begin_disabled(!enabled);
    if ribbon_split::trigger(ui, icons, POPUP, size[1]) && enabled {
        ui.open_popup(POPUP);
    }
    drop(disabled);
    projection_rows(ui, state, actions);
}

fn projection_rows(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(_popup) = ui.popup_menu(POPUP) else {
        return;
    };
    for (label, command) in COMMANDS {
        let action = GuiShellAction::Command(command);
        let enabled = action.dispatchable(state);
        if ui.menu_row_config(label).enabled(enabled).build() {
            actions.push(action);
        }
    }
    // Only a sheet metal part with a flat pattern can have it, and the application makes none.
    ui.menu_row_config("Project Flat Pattern")
        .enabled(false)
        .build();
}
