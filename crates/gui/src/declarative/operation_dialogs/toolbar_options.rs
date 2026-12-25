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

    /// Draw the button and its menu inside the toolbar; true when the user chooses Close.
    pub(super) fn draw(&mut self, ui: &Ui) -> bool {
        self.is_pointed = ui.is_window_hovered();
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
mod tests {
    use super::*;

    #[test]
    fn a_toolbar_fades_only_when_the_pointer_is_away() {
        let mut options = ToolbarOptions::default();
        assert_eq!(options.alpha(), 1.);
        options.fades = true;
        assert_eq!(options.alpha(), FADED);
        options.is_pointed = true;
        assert_eq!(options.alpha(), 1.);
    }
}
