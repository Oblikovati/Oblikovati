// SPDX-License-Identifier: GPL-2.0-only
//! A line in the property panel that the user measures on the display with a ruler (#4405).
use imgui::{StyleColor, Ui};
use oblikovati_command_core::CustomViewId;

const REFERENCE_LINE: &str = "reference_line";
/// Height in pixels of the marks at the two ends of the line.
const MARK_HEIGHT: f32 = 12.;

/// The identity of the view with a line of `length` pixels. A narrow panel shows a shorter line,
/// thus the bounds of the view tell the length that the user sees.
///
/// # Example
/// ```
/// assert_eq!(oblikovati_gui::reference_line_view(378.0).0, "reference_line:378");
/// ```
pub fn reference_line_view(length: f32) -> CustomViewId {
    CustomViewId(format!("{REFERENCE_LINE}:{length}"))
}

/// The length in pixels when `view` is this line.
fn length_of(view: &CustomViewId) -> Option<f32> {
    let length = view.0.strip_prefix(REFERENCE_LINE)?.strip_prefix(':')?;
    length.parse().ok()
}

/// Draw the line; `false` when `view` is another view.
pub(super) fn draw(ui: &Ui, view: &CustomViewId) -> bool {
    let Some(length) = length_of(view) else {
        return false;
    };
    let length = length.min(ui.content_region_avail()[0]).floor();
    let [left, top] = ui.cursor_screen_pos();
    let (right, bottom) = (left + length, top + MARK_HEIGHT);
    let middle = (top + bottom) / 2.;
    let colour = ui.style_color(StyleColor::Text);
    let list = ui.get_window_draw_list();
    for ends in [
        [[left, middle], [right, middle]],
        [[left, top], [left, bottom]],
        [[right - 1., top], [right - 1., bottom]],
    ] {
        list.add_line(ends[0], ends[1], colour).build();
    }
    ui.dummy([length, MARK_HEIGHT]);
    true
}

#[cfg(test)]
#[path = "reference_line_tests.rs"]
mod tests;
