// SPDX-License-Identifier: GPL-2.0-only
//! The options of a mini-toolbar: it stays where the user moves it, and it fades while the pointer
//! is away from it (#4378, #4395).

use crate::accessible_controls::AccessibleControls;
use imgui::Ui;

const MENU: &str = "##mini-toolbar-options";
const FADED: f32 = 0.45;

#[derive(Default)]
pub(super) struct ToolbarOptions {
    /// The toolbar opens again at the place where the user left it.
    pub(super) keeps_place: bool,
    fades: bool,
    is_pointed: bool,
    /// The place of the pointer when the toolbar opened, or in the last frame with an open menu.
    menu_pointer: Option<[f32; 2]>,
}

impl ToolbarOptions {
    pub(super) const fn alpha(&self) -> f32 {
        if self.fades && !self.is_pointed {
            FADED
        } else {
            1.
        }
    }

    /// Read the pointer before the toolbar draws. True when the toolbar must show only its values.
    /// An open menu is outside the window of the toolbar, thus it also counts. After the choice of
    /// a row the pointer is still there, and the toolbar waits until the pointer moves.
    pub(super) fn follow_pointer(&mut self, ui: &Ui) -> bool {
        let over = imgui::WindowHoveredFlags::ROOT_AND_CHILD_WINDOWS
            | imgui::WindowHoveredFlags::ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM;
        let has_menu = crate::widget_abi::any_popup_open(ui);
        let is_over = ui.is_window_hovered_with_flags(over);
        self.is_pointed = self.keeps_full(has_menu, ui.io().mouse_pos) || is_over;
        self.alpha() < 1.
    }

    /// A toolbar that opens shows all its rows until the pointer moves.
    pub(super) fn show_all(&mut self, ui: &Ui) {
        self.menu_pointer = Some(ui.io().mouse_pos);
    }

    fn keeps_full(&mut self, has_menu: bool, pointer: [f32; 2]) -> bool {
        self.menu_pointer = match self.menu_pointer {
            _ if has_menu => Some(pointer),
            Some(at) if at == pointer => Some(at),
            _ => None,
        };
        self.menu_pointer.is_some()
    }

    /// Draw the button and its menu inside the toolbar; true when the user chooses Close.
    pub(super) fn draw(&mut self, ui: &Ui) -> bool {
        if ui.push_button("Options") {
            ui.open_popup(MENU);
        }
        let Some(_menu) = ui.popup_menu(MENU) else {
            return false;
        };
        ui.menu_row_config("Pin Mini-Toolbar Position")
            .build_with_ref(&mut self.keeps_place);
        ui.menu_row_config("Auto Fade")
            .build_with_ref(&mut self.fades);
        ui.menu_row("Close")
    }
}

#[cfg(test)]
#[path = "toolbar_options_tests.rs"]
mod tests;
