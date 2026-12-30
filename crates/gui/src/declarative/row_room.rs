// SPDX-License-Identifier: GPL-2.0-only
//! The commands that have room in the row before its options control.

use imgui::Ui;
use std::collections::BTreeMap;

/// The width of a button that shows only its picture; a wider entry gives its width when drawn.
const COMPACT: f32 = 24.;

/// The room of one row, and the widths that its entries had in the last frame.
#[derive(Default)]
pub(crate) struct RowRoom {
    widths: BTreeMap<String, f32>,
    is_full: bool,
}

impl RowRoom {
    /// Start a row that has all its room. Example: `room.start()` before the first command.
    pub(crate) fn start(&mut self) {
        self.is_full = false;
    }

    /// Draw an entry and stay on its line. The first entry without room ends the row, because a
    /// part of a button is not usable and the options control must stay in the window (#4429).
    /// Example: `room.draw(ui, "Save", || ui.push_button("Save"))`.
    pub(crate) fn draw(&mut self, ui: &Ui, name: &str, entry: impl FnOnce()) {
        let style = ui.clone_style();
        let gap = style.item_spacing[0];
        let options = ui.calc_text_size("...")[0] + 2. * style.frame_padding[0];
        let width = self.widths.get(name).copied().unwrap_or(COMPACT);
        self.is_full |= ui.content_region_avail()[0] < width + gap + options;
        if self.is_full {
            return;
        }
        let start = ui.cursor_pos()[0];
        entry();
        ui.same_line();
        let width = ui.cursor_pos()[0] - start - gap;
        self.widths.insert(name.to_owned(), width);
    }
}
