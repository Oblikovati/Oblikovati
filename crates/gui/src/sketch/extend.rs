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
    super::constraint_prompts::draw_sketch_modify_context_menu(
        ui,
        MENU_ID,
        state.sketch_extend_active,
        "Extend",
        GuiShellAction::SketchExtend(GuiSketchExtendAction::Cancel),
        actions,
    );
}
