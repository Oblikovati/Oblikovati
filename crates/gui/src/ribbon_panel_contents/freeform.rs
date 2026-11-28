// SPDX-License-Identifier: GPL-2.0-only
//! Freeform ribbon panel controls: Edit (`Edit Form`) and Tools (`Select Through`) (#3918).
use crate::{GuiCommandState, GuiFreeformAction, GuiShellAction, icons::GuiRibbonIcons};
use imgui::{StyleColor, Ui};

pub(super) fn freeform_edit_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    icons.command_button(
        ui,
        "Edit Form",
        GuiShellAction::Freeform(GuiFreeformAction::OpenEditForm),
        state,
        size,
        actions,
    );
}

pub(super) fn freeform_tools_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let action = GuiShellAction::Freeform(GuiFreeformAction::ToggleSelectThrough);
    let lit = ui.style_color(StyleColor::ButtonActive);
    let _highlight = state
        .freeform_select_through
        .then(|| ui.push_style_color(StyleColor::Button, lit));
    icons.command_button(ui, "Select Through", action, state, size, actions);
}
