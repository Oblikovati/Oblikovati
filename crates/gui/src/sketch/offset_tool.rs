// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Offset command actions, status, and active right-click context menu.
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

/// Interactive Offset command actions dispatched from ribbon or active context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchOffsetAction {
    Start,
    Cancel,
    Continue,
    ToggleLoopSelect,
    ToggleConstrainOffset,
    MenuDismissed,
}

impl GuiSketchOffsetAction {
    /// Whether this Offset action can run in the current GUI state.
    pub fn enabled(self, state: &GuiCommandState) -> bool {
        match self {
            Self::Start => state.sketch_at_ready && !state.transaction_open,
            Self::Cancel
            | Self::ToggleLoopSelect
            | Self::ToggleConstrainOffset
            | Self::MenuDismissed => state.sketch_offset.is_some(),
            Self::Continue => state
                .sketch_offset
                .is_some_and(|status| status.can_continue),
        }
    }
}

/// Active stage of the 2D Sketch Offset command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchOffsetStage {
    SelectCurve,
    SelectMoreOrContinue,
    SelectPosition,
}

/// Live UI state of the active 2D Sketch Offset command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSketchOffsetStatus {
    pub stage: GuiSketchOffsetStage,
    pub loop_select: bool,
    pub constrain_offset: bool,
    pub can_continue: bool,
}

const MENU_ID: &str = "##offset-command-menu";

/// Render the active Offset context menu when right-clicking over the sketch canvas.
pub(crate) fn command_menu(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(status) = state.sketch_offset else {
        return;
    };
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(MENU_ID);
        if status.stage == GuiSketchOffsetStage::SelectPosition {
            actions.push(GuiShellAction::SketchOffset(
                GuiSketchOffsetAction::MenuDismissed,
            ));
        }
    }
    let Some(_popup) = ui.begin_popup(MENU_ID) else {
        return;
    };
    if ui.is_key_pressed(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchOffset(
            GuiSketchOffsetAction::MenuDismissed,
        ));
        return;
    }
    if status.can_continue && ui.menu_item("Continue") {
        actions.push(GuiShellAction::SketchOffset(
            GuiSketchOffsetAction::Continue,
        ));
    }
    if ui
        .menu_item_config("Loop Select")
        .selected(status.loop_select)
        .build()
    {
        actions.push(GuiShellAction::SketchOffset(
            GuiSketchOffsetAction::ToggleLoopSelect,
        ));
    }
    if ui
        .menu_item_config("Constrain Offset")
        .selected(status.constrain_offset)
        .build()
    {
        actions.push(GuiShellAction::SketchOffset(
            GuiSketchOffsetAction::ToggleConstrainOffset,
        ));
    }
    ui.separator();
    if ui.menu_item("Done") || ui.menu_item("Cancel") {
        actions.push(GuiShellAction::SketchOffset(GuiSketchOffsetAction::Cancel));
    }
}
