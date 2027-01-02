// SPDX-License-Identifier: GPL-2.0-only
//! The height of a table of the Parameters window: all rows when the window has the room.

use crate::GuiParameterRow;
use imgui::Ui;

/// A table with more rows than its room gets a scroll bar, but shows at least these rows.
const LEAST_ROWS: usize = 4;
/// The lines below the last table: the new parameter, the linked parameters, and the groups.
const LINES_BELOW: f32 = 6.;

/// Example: `begin_table_with_sizing(ui, title, 10, flags, [0., fitting(ui, rows)], 0.)`.
pub(super) fn fitting(ui: &Ui, rows: &[&GuiParameterRow]) -> f32 {
    let padding = 2. * ui.clone_style().cell_padding[1];
    let lines = [ui.text_line_height(), ui.frame_height()].map(|line| line + padding);
    let free = ui.content_region_avail()[1];
    // The table of the user parameters is the last one.
    let is_last = rows
        .iter()
        .any(|row| row.detail.parameter_info.kind == "user");
    let room = match is_last {
        true => free - LINES_BELOW * ui.frame_height_with_spacing(),
        false => free / 3.,
    };
    height(lines, rows.len(), room)
}

fn height([titles, row]: [f32; 2], rows: usize, room: f32) -> f32 {
    // The frame of the table has two pixels.
    let of = |rows: usize| titles + row * rows as f32 + 2.;
    of(rows).min(room.max(of(LEAST_ROWS)))
}

#[test]
fn a_table_uses_the_room_of_the_window_but_has_no_empty_rows() {
    assert_eq!(height([20., 30.], 2, 500.), 82.);
    assert_eq!(height([20., 30.], 40, 500.), 500.);
    assert_eq!(height([20., 30.], 40, 20.), 142.);
}
