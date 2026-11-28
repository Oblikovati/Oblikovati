// SPDX-License-Identifier: GPL-2.0-only
//! Freeform ribbon Edit and Tools panel controls (#3918).
use crate::{GuiCommandState, GuiFreeformAction, GuiFreeformSubdivideAction, GuiShellAction};
use imgui::Ui;

pub(super) fn freeform_edit(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (pos0, size0) = icons.appearance.cell(0);
    icons.cursor(ui, origin, pos0);
    icons.command_button(
        ui,
        "Subdivide",
        GuiShellAction::Freeform(GuiFreeformAction::Subdivide(
            GuiFreeformSubdivideAction::Open,
        )),
        state,
        size0,
        actions,
    );
}

pub(super) fn freeform_tools(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (pos0, size0) = icons.appearance.cell(0);
    icons.cursor(ui, origin, pos0);
    icons.command_button(
        ui,
        "Toggle Smooth",
        GuiShellAction::Freeform(GuiFreeformAction::ToggleSmooth),
        state,
        size0,
        actions,
    );
    let (pos1, size1) = icons.appearance.cell(1);
    icons.cursor(ui, origin, pos1);
    icons.command_button(
        ui,
        "Add Distance",
        GuiShellAction::Freeform(GuiFreeformAction::AddDistance),
        state,
        size1,
        actions,
    );
    let (pos2, size2) = icons.appearance.cell(2);
    icons.cursor(ui, origin, pos2);
    let lit = ui.style_color(imgui::StyleColor::ButtonActive);
    let _highlight = state
        .freeform_translucent
        .then(|| ui.push_style_color(imgui::StyleColor::Button, lit));
    icons.command_button(
        ui,
        "Toggle Translucent",
        GuiShellAction::Freeform(GuiFreeformAction::ToggleTranslucent),
        state,
        size2,
        actions,
    );
}
