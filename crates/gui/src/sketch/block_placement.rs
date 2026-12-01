// SPDX-License-Identifier: GPL-2.0-only
//! Active block-placement context menu and status.
use super::block_state::GuiSketchBlockAction;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

/// Live status for the active Place Block command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSketchBlockPlacementStatus {
    pub autoproject: bool,
}

const MENU_ID: &str = "##block-placement-menu";

/// Render the active Place Block context menu when right-clicking over the sketch canvas.
pub(crate) fn command_menu(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(status) = state.sketch_block_placement else {
        return;
    };
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(MENU_ID);
    }
    let Some(_popup) = ui.begin_popup(MENU_ID) else {
        return;
    };
    if let Some(_snaps) = ui.begin_menu("Point Snaps")
        && ui
            .menu_item_config("Autoproject")
            .selected(status.autoproject)
            .build()
    {
        actions.push(GuiShellAction::SketchBlock(
            GuiSketchBlockAction::ToggleAutoproject,
        ));
    }
    ui.separator();
    if ui.menu_item("Cancel") {
        actions.push(GuiShellAction::SketchBlock(
            GuiSketchBlockAction::CancelPlacement,
        ));
    }
}
