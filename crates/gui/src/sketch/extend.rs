// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Extend command actions and active right-click context menu.
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

/// Interactive Extend command actions dispatched from ribbon or active context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchExtendAction {
    Start,
    Cancel,
}

impl GuiSketchExtendAction {
    /// Whether this Extend action can run in the current GUI state; example: `GuiSketchExtendAction::Start.enabled(&state)`.
    pub fn enabled(self, state: &GuiCommandState) -> bool {
        match self {
            Self::Start => state.sketch_at_ready && !state.transaction_open,
            Self::Cancel => state.sketch_extend_active,
        }
    }
}

const MENU_ID: &str = "##extend-command-menu";

/// Render the active Extend context menu when right-clicking over the sketch canvas.
pub(crate) fn command_menu(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    if !state.sketch_extend_active {
        return;
    }
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(MENU_ID);
    }
    let Some(_popup) = ui.begin_popup(MENU_ID) else {
        return;
    };
    if ui.menu_item("Cancel") {
        actions.push(GuiShellAction::SketchExtend(GuiSketchExtendAction::Cancel));
    }
    ui.separator();
    let _ = ui.menu_item_config("Extend").selected(true).build();
    let _ = ui.menu_item_config("Trim").enabled(false).build();
    let _ = ui.menu_item_config("Split").enabled(false).build();
}
