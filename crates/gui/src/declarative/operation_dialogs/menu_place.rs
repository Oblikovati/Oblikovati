// SPDX-License-Identifier: GPL-2.0-only
//! The place of the marking menu: its center is at the cursor, but the window contains all of the
//! menu, thus the user can click each row (#4430).

use imgui::{Condition, Ui};

#[derive(Default)]
pub(super) struct MenuPlace {
    /// The cursor at the time when the menu opened.
    anchor: [f32; 2],
    /// The size from the last frame. The library hides the first frame of a menu to measure it, thus
    /// the size is known before the menu is visible.
    size: Option<[f32; 2]>,
}

impl MenuPlace {
    /// A new menu opens at the cursor, and its size is not known. The library places a menu without
    /// directions; the other one has three rows of directions with the height `row`.
    pub(super) fn prepare(&mut self, ui: &Ui, is_new: bool, row: Option<f32>) {
        if is_new {
            self.anchor = ui.io().mouse_pos;
            self.size = None;
        }
        if let Some(row) = row {
            self.apply(ui, 1.5 * (row + ui.clone_style().item_spacing[1]));
        }
    }

    /// Keep the size of the drawn menu; false when it is closed.
    pub(super) fn note_size(&mut self, size: Option<[f32; 2]>) -> bool {
        self.size = size;
        size.is_some()
    }

    /// Place the next window. The center of its directions is `to_center` below its top.
    fn apply(&self, ui: &Ui, to_center: f32) {
        let top = (self.anchor[1] - to_center).max(0.);
        let moved = self.size.and_then(|size| {
            let wanted = [self.anchor[0] - 0.5 * size[0], top];
            let kept = kept_inside(wanted, size, ui.io().display_size);
            (kept != wanted).then_some(kept)
        });
        match moved {
            Some(corner) => crate::widget_abi::window_position(ui, corner, Condition::Always),
            None => crate::widget_abi::window_position_with_pivot(
                ui,
                [self.anchor[0], top],
                [0.5, 0.],
                Condition::Appearing,
            ),
        }
    }
}

/// The corner nearest to `corner` that keeps the menu in the display. A menu that is larger than the
/// display starts at the left and at the top.
fn kept_inside(corner: [f32; 2], size: [f32; 2], display: [f32; 2]) -> [f32; 2] {
    [0, 1].map(|axis| corner[axis].min(display[axis] - size[axis]).max(0.))
}

#[cfg(test)]
#[path = "menu_place_tests.rs"]
mod tests;
