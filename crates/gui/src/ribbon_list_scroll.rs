// SPDX-License-Identifier: GPL-2.0-only
//! Keep the list of a ribbon panel in the window. Its commands stand in two rows, thus a long list
//! goes to the right, and a mouse with one wheel must move it in that direction (#4405).
use imgui::Ui;

/// Free space between a list and the edge of the window.
pub(crate) const EDGE: f32 = 8.;
/// One notch of the wheel moves the list by this part of its shown width, as far as one column.
const PART_OF_LIST: f32 = 0.67;
const COLUMN: f32 = 116.;

/// Turn the wheel over the open list or row to move its commands sideways. The result tells that
/// the next frame has a different place for them.
///
/// Example: `layout.pending_layout |= wheel_moves_sideways(ui, factor);`
pub(crate) fn wheel_moves_sideways(ui: &Ui, factor: f32) -> bool {
    let turns = ui.io().mouse_wheel;
    let is_over = ui.is_window_hovered_with_flags(imgui::WindowHoveredFlags::CHILD_WINDOWS);
    // ImGui itself moves the list sideways while Shift is down.
    if turns == 0. || !is_over || ui.io().key_shift || ui.io().key_ctrl {
        return false;
    }
    let (from, end) = (ui.scroll_x(), ui.scroll_max_x());
    let step = (COLUMN * factor).min(ui.window_size()[0] * PART_OF_LIST);
    let to = (from - turns * step).clamp(0., end.max(0.));
    ui.set_scroll_x(to);
    to != from
}

/// The start of a list with this length that stays before the `end` of the window.
fn inside(from: f32, length: f32, end: f32) -> f32 {
    from.min(end - length - EDGE).max(EDGE)
}

/// The list of one panel, before it is put in the window.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ListPlace {
    /// The side that touches its button, and the top.
    pub at: [f32; 2],
    /// The list goes to the left of `at`.
    pub ends_at_x: bool,
    /// The list stands beside its button, and it must not cover it.
    pub is_beside: bool,
    /// The size that shows all commands.
    pub size: [f32; 2],
}

impl ListPlace {
    /// The place and the size in `window`. A list that is too wide gets `bar` more height for its
    /// scroll bar, thus the bar does not cover the commands.
    ///
    /// Example: `let (position, size) = place.in_window([640., 480.], 14.);`
    pub(crate) fn in_window(self, window: [f32; 2], bar: f32) -> ([f32; 2], [f32; 2]) {
        let [x, y] = self.at;
        let room = match (self.is_beside, self.ends_at_x) {
            (false, _) => window[0] - 2. * EDGE,
            (true, true) => x - EDGE,
            (true, false) => window[0] - x - EDGE,
        };
        let width = self.size[0].min(room).max(1.);
        let height = self.size[1] + if width < self.size[0] { bar } else { 0. };
        let height = height.min(window[1] - 2. * EDGE).max(1.);
        let left = if self.ends_at_x { x - width } else { x };
        let left = inside(left, width, window[0]);
        // A list below the ribbon keeps its top, because the ribbon is above it.
        let top = if self.is_beside {
            inside(y, height, window[1])
        } else {
            y
        };
        ([left, top], [width, height])
    }
}

#[cfg(test)]
#[path = "ribbon_list_scroll/tests.rs"]
mod tests;
