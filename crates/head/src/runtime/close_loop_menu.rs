// SPDX-License-Identifier: GPL-2.0-only
//! The menu of the right mouse button while the user selects the curves of Close Loop (#4430).

use super::{
    DesktopRuntime, marking_menu::OpenMenu, shell_actions::close_loop::CLOSE_LOOP,
    sketch_menu::cancel_sectors,
};
use oblikovati_gui::{GuiShellAction, GuiViewportMenu};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn close_loop_is_active(&self) -> bool {
        self.active_sketch_tool().as_deref() == Some(CLOSE_LOOP)
    }

    /// Open the menu of the active Close Loop; false when another command has the mouse.
    pub(super) fn open_close_loop_menu(&mut self, position: [i32; 2]) -> bool {
        if !self.close_loop_is_active() || self.pixel_is_over_ui(position) {
            return false;
        }
        self.frame.viewport_menu.show(OpenMenu::CloseLoop, None);
        true
    }

    /// OK accepts the selected curves, as the Enter key. Cancel changes nothing.
    pub(super) fn close_loop_menu(&self) -> GuiViewportMenu {
        let mut sectors = cancel_sectors("Cancel (ESC)");
        sectors[0].row.action = GuiShellAction::AnswerCloseLoop(true);
        self.menu_of(sectors, Vec::new())
    }
}
