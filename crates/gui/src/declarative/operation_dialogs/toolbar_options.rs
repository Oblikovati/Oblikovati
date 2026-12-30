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
    /// An open menu or list of the toolbar is outside its window, thus it also counts.
    pub(super) fn follow_pointer(&mut self, ui: &Ui) -> bool {
        let over = imgui::WindowHoveredFlags::ROOT_AND_CHILD_WINDOWS
            | imgui::WindowHoveredFlags::ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM;
        self.is_pointed =
            ui.is_window_hovered_with_flags(over) || crate::widget_abi::any_popup_open(ui);
        self.alpha() < 1.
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
