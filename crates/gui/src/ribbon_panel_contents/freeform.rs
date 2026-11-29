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

pub(super) fn freeform_modify_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::freeform_crease_dialog::ribbon_menu::draw(ui, origin, state, icons, actions);
    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    icons.command_button(
        ui,
        "Weld Vertices",
        GuiShellAction::Freeform(GuiFreeformAction::OpenWeldVertices),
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
    let lit = ui.style_color(StyleColor::ButtonActive);
    for (index, (label, action, highlighted)) in [
        (
            "Toggle Smooth",
            GuiShellAction::Freeform(GuiFreeformAction::ToggleSmooth),
            false,
        ),
        (
            "Add Distance",
            GuiShellAction::Freeform(GuiFreeformAction::AddDistance(
                crate::GuiFreeformAddDistanceAction::Open,
            )),
            false,
        ),
        (
            "Toggle Translucent",
            GuiShellAction::Freeform(GuiFreeformAction::ToggleTranslucent),
            state.freeform_translucent,
        ),
        (
            "Select Through",
            GuiShellAction::Freeform(GuiFreeformAction::ToggleSelectThrough),
            state.freeform_select_through,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let _highlight = highlighted.then(|| ui.push_style_color(StyleColor::Button, lit));
        icons.command_button(ui, label, action, state, size, actions);
    }
}
