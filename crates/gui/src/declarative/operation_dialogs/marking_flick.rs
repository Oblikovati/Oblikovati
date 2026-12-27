// SPDX-License-Identifier: GPL-2.0-only
//! A drag with the right mouse button starts a command of the marking menu (#4422).
//!
//! A person who knows the menu presses, moves to the direction of the command, and lets go. The
//! menu of a part opens at the press and the menu of a sketch opens at the release, thus the
//! window keeps the movement until the menu can use it.

use super::viewport_menu::{GuiViewportMenu, GuiViewportMenuRow};
use imgui::{MouseButton, Ui};

/// The movement of the right button from its press to its release.
#[derive(Default)]
pub(super) struct MarkingFlick {
    pressed_at: Option<[f32; 2]>,
    moved: Option<[f32; 2]>,
}

impl MarkingFlick {
    /// Follow the button; call it one time in each frame.
    pub(super) fn follow(&mut self, ui: &Ui) {
        let at = ui.io().mouse_pos;
        if ui.is_mouse_clicked(MouseButton::Right) {
            self.pressed_at = Some(at);
            self.moved = None;
        }
        if ui.is_mouse_released(MouseButton::Right) {
            let from = self.pressed_at.take();
            self.moved = from.map(|from| [at[0] - from[0], at[1] - from[1]]);
        }
    }

    /// The command in the direction of the movement, one time; `None` for a click.
    pub(super) fn take_row<'a>(
        &mut self,
        menu: &'a GuiViewportMenu,
        reach: f32,
    ) -> Option<&'a GuiViewportMenuRow> {
        let quadrant = flicked_quadrant(self.moved.take()?, reach)?;
        let mut sectors = menu.sectors.iter();
        let sector = sectors.find(|sector| sector.quadrant == quadrant);
        sector.map(|sector| &sector.row)
    }
}

/// The quadrant of the API (0 is north, then clockwise) of a movement longer than `reach`.
fn flicked_quadrant([right, down]: [f32; 2], reach: f32) -> Option<u8> {
    if right.hypot(down) <= reach {
        return None;
    }
    let turn = right.atan2(-down) / std::f32::consts::FRAC_PI_4;
    // The sectors have their centers at the multiples of 45 degrees.
    Some(turn.round().rem_euclid(8.) as u8)
}

#[cfg(test)]
#[path = "marking_flick_tests.rs"]
mod tests;
