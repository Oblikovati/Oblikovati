// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon commands for Create Freeform and Freeform > Create panels (#3918).
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

pub(super) fn draw(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let commands = [
        (
            "Box",
            GuiShellAction::FreeformBox(crate::GuiFreeformBoxAction::Open),
        ),
        (
            "Face",
            GuiShellAction::FreeformFace(crate::GuiFreeformFaceAction::Open),
        ),
    ];
    for (index, (label, action)) in commands.into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(ui, label, action, state, size, actions);
    }
}
